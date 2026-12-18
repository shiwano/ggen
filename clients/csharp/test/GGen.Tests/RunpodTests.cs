using System.Diagnostics;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;

namespace GGen.Tests;

/// <summary>A <c>ggen-fake-provider runpod</c> that <c>ggen</c> is pointed at, through the environment, until disposed.</summary>
internal sealed class FakeRunpod : IAsyncDisposable
{
    public const string Key = "conformance-key";
    private static readonly HttpClient Http = new();
    private readonly Process _process;
    private readonly string _control;
    private readonly List<string> _env = [];

    public FakeRunpod()
    {
        var path = Path.Combine(Support.Root, "target/debug", Support.IsWindows ? "ggen-fake-provider.exe" : "ggen-fake-provider");
        var info = new ProcessStartInfo(path) { RedirectStandardInput = true, RedirectStandardOutput = true, UseShellExecute = false };
        foreach (var arg in new[] { "runpod", "--ggen", Support.TestBinary, "--api-key", Key, "--lease-ttl", "1" })
        {
            info.ArgumentList.Add(arg);
        }
        _process = Process.Start(info)!;
        using var started = JsonDocument.Parse(_process.StandardOutput.ReadLine()!);
        _control = started.RootElement.GetProperty("control").GetString()!;
        foreach (var p in started.RootElement.GetProperty("env").EnumerateObject())
        {
            Set(p.Name, p.Value.GetString());
        }
        Set("RUNPOD_API_KEY", Key);
    }

    private void Set(string name, string? value)
    {
        _env.Add(name);
        Environment.SetEnvironmentVariable(name, value);
    }

    public async Task<JsonNode?> Call(HttpMethod method, string path, JsonNode? body = null)
    {
        using var request = new HttpRequestMessage(method, $"{_control}/{path}");
        if (body != null)
        {
            request.Content = new StringContent(body.ToJsonString(), System.Text.Encoding.UTF8, "application/json");
        }
        using var response = await Http.SendAsync(request, TestContext.Current.CancellationToken);
        var text = await response.Content.ReadAsStringAsync(TestContext.Current.CancellationToken);
        Assert.True(response.IsSuccessStatusCode, text);
        return JsonNode.Parse(text);
    }

    public async Task<JsonArray> Pods() => (JsonArray)(await Call(HttpMethod.Get, "instances"))!;

    public async ValueTask DisposeAsync()
    {
        foreach (var name in _env)
        {
            Environment.SetEnvironmentVariable(name, null);
        }
        _process.StandardInput.Close();
        await _process.WaitForExitAsync();
        _process.Dispose();
    }
}

/// <summary>The cases of <c>tests/conformance/runpod.json</c> and what is particular to this client. Its tests run one at a time, as each sets the environment.</summary>
public sealed class RunpodTests : IDisposable
{
    private readonly Dirs _dirs = new();
    private readonly string _bin;

    public RunpodTests() => _bin = _dirs.BinaryDir();

    public void Dispose() => _dirs.Dispose();

    private static CancellationToken Token => TestContext.Current.CancellationToken;

    private static readonly JsonElement Cases = JsonDocument.Parse(File.ReadAllBytes(Path.Combine(Support.Root, "tests/conformance/runpod.json"))).RootElement.GetProperty("cases");

    public static TheoryData<string> CaseNames() => [.. Cases.EnumerateArray().Select(c => c.GetProperty("name").GetString()!)];

    [Theory]
    [MemberData(nameof(CaseNames))]
    public async Task Conformance(string name)
    {
        var c = Cases.EnumerateArray().First(c => c.GetProperty("name").GetString() == name);
        var sessions = new List<GGenSession>();
        await using var fake = new FakeRunpod();
        try
        {
            var i = 0;
            foreach (var s in c.GetProperty("steps").EnumerateArray())
            {
                var at = $"step {i++}";
                var expect = s.TryGetProperty("expect", out var e) ? e : default;
                Dictionary<string, JsonNode?> result = [];
                try
                {
                    result = await Step(s, sessions, fake);
                    Assert.False(Has(expect, "error", out _), $"{at}: expected a failure");
                }
                catch (GGenException error) when (Has(expect, "error", out var want))
                {
                    Assert.Equal(want.GetProperty("code").GetString(), ErrorCodes.Name(error.Code));
                    if (want.TryGetProperty("message", out var message))
                    {
                        Assert.Matches(new Regex(message.GetString()!), error.Message);
                    }
                }
                if (Has(expect, "provision", out var provision))
                {
                    Assert.Equal(provision.EnumerateArray().Select(p => p.GetString()), ((JsonArray)result["provision"]!).Select(p => (string?)p));
                }
                if (Has(expect, "outputs", out var outputs))
                {
                    Contains(result["outputs"], outputs, $"{at}.outputs");
                }
                foreach (var key in new[] { "instances", "stopped" })
                {
                    if (Has(expect, key, out var items))
                    {
                        ContainsAll(result[key], items, $"{at}.{key}");
                    }
                }
                if (Has(expect, "created", out var created))
                {
                    ContainsAll(await fake.Call(HttpMethod.Get, "created"), created, $"{at}.created");
                }
                if (Has(expect, "pods", out var pods))
                {
                    ContainsAll(await fake.Pods(), pods, $"{at}.pods");
                }
            }
        }
        finally
        {
            sessions.Reverse();
            foreach (var ggen in sessions)
            {
                await ggen.CloseAsync();
            }
        }
    }

    private static bool Has(JsonElement e, string key, out JsonElement value)
    {
        value = default;
        return e.ValueKind == JsonValueKind.Object && e.TryGetProperty(key, out value);
    }

    private static string? Str(JsonElement e, string key) => Has(e, key, out var v) ? v.GetString() : null;

    private static int? Int(JsonElement e, string key) => Has(e, key, out var v) ? v.GetInt32() : null;

    private GGenOptions Options(string? apiKey) => new() { BinaryDir = _bin, Runpod = new GGenRunpodOptions { ApiKey = apiKey } };

    private async Task<Dictionary<string, JsonNode?>> Step(JsonElement s, List<GGenSession> sessions, FakeRunpod fake)
    {
        if (Has(s, "fake", out var state))
        {
            await fake.Call(HttpMethod.Patch, "state", JsonNode.Parse(state.GetRawText()));
            return [];
        }
        if (Has(s, "open", out var open))
        {
            var gpu = open.GetProperty("gpu");
            var provision = new JsonArray();
            var ggen = await GGenSession.OpenAsync(new GGenOptions
            {
                BinaryDir = _bin,
                Runpod = new GGenRunpodOptions
                {
                    Gpu = gpu.ValueKind == JsonValueKind.Array ? [.. gpu.EnumerateArray().Select(g => g.GetString()!)] : [gpu.GetString()!],
                    Name = Str(open, "name"),
                    ContainerDisk = Int(open, "containerDisk"),
                    UnusedTimeout = Int(open, "unusedTimeout"),
                    ApiKey = Str(open, "apiKey"),
                },
                ApiKey = Str(open, "ggenApiKey"),
                HfToken = Str(open, "hfToken"),
                CivitaiToken = Str(open, "civitaiToken"),
                ProvisionProgress = new Reporter<GGenProvision>(p =>
                {
                    if (provision.Count == 0 || (string?)provision[^1] != p.Status)
                    {
                        provision.Add(p.Status);
                    }
                }),
            }, Token);
            sessions.Add(ggen);
            return new() { ["provision"] = provision };
        }
        if (Has(s, "connect", out var connect))
        {
            var name = connect.GetProperty("name").GetString();
            var instances = await GGenSession.ListInstancesAsync(new GGenOptions { BinaryDir = _bin }, Token);
            var instance = instances.FirstOrDefault(i => i.Name == name) ?? throw new InvalidOperationException($"no instance named {name}");
            sessions.Add(await GGenSession.OpenAsync(new GGenOptions { BinaryDir = _bin, Url = instance.Url, ApiKey = Str(connect, "ggenApiKey") }, Token));
            return [];
        }
        if (Has(s, "generate", out var generate))
        {
            var request = new GGenRawRequest(generate.GetProperty("kind").GetString()!) { Inputs = (JsonObject)JsonNode.Parse(generate.GetProperty("inputs").GetRawText())! };
            var result = await sessions[^1].GenerateAsync(request, cancellationToken: Token);
            return new() { ["outputs"] = new JsonObject(result.Outputs.Select(o => KeyValuePair.Create(o.Key, (JsonNode?)ConformanceTests.View(o.Value)))) };
        }
        if (Has(s, "close", out _))
        {
            var last = sessions[^1];
            sessions.RemoveAt(sessions.Count - 1);
            await last.CloseAsync();
            return [];
        }
        if (Has(s, "instances", out var list))
        {
            return new() { ["instances"] = View(await GGenSession.ListInstancesAsync(Options(Str(list, "apiKey")), Token)) };
        }
        if (Has(s, "stop", out var stop))
        {
            var names = Has(stop, "names", out var n) ? n.EnumerateArray().Select(x => x.GetString()!).ToList() : null;
            var force = Has(stop, "force", out var f) && f.GetBoolean();
            return new() { ["stopped"] = View(await GGenSession.StopInstancesAsync(names, force, Options(Str(stop, "apiKey")), Token)) };
        }
        throw new InvalidOperationException($"no action in {s}");
    }

    private static JsonArray View(IReadOnlyList<GGenInstance> instances) =>
    [
        .. instances.Select(i => new JsonObject
        {
            ["provider"] = i.Provider,
            ["id"] = i.Id,
            ["name"] = i.Name,
            ["gpu"] = i.Gpu,
            ["status"] = i.Status,
            ["createdAt"] = i.CreatedAt,
            ["url"] = i.Url,
            ["jobs"] = i.Jobs,
        }),
    ];

    private static void ContainsAll(JsonNode? actual, JsonElement expected, string path)
    {
        var array = Assert.IsType<JsonArray>(actual);
        Assert.True(array.Count == expected.GetArrayLength(), $"{path}: {array.ToJsonString()}");
        var i = 0;
        foreach (var item in expected.EnumerateArray())
        {
            Contains(array[i], item, $"{path}[{i}]");
            i++;
        }
    }

    /// <summary>Asserts that <paramref name="actual"/> holds the expected values; <c>{"$suffix": [...]}</c> matches an array that ends with them.</summary>
    private static void Contains(JsonNode? actual, JsonElement expected, string path)
    {
        if (expected.ValueKind != JsonValueKind.Object)
        {
            var want = JsonNode.Parse(expected.GetRawText());
            Assert.True(JsonNode.DeepEquals(actual, want), $"{path}: want {expected}, got {actual?.ToJsonString() ?? "null"}");
            return;
        }
        if (expected.TryGetProperty("$suffix", out var suffix))
        {
            var array = Assert.IsType<JsonArray>(actual);
            var tail = new JsonArray([.. array.Skip(array.Count - suffix.GetArrayLength()).Select(n => n?.DeepClone())]);
            Assert.True(JsonNode.DeepEquals(tail, JsonNode.Parse(suffix.GetRawText())), $"{path}: {array.ToJsonString()}");
            return;
        }
        var obj = Assert.IsType<JsonObject>(actual);
        foreach (var p in expected.EnumerateObject())
        {
            Contains(obj[p.Name], p.Value, $"{path}.{p.Name}");
        }
    }

    [Fact]
    public async Task ThePodOfASessionThatExitsUnexpectedlyStopsOnceItsLeaseExpires()
    {
        await using var fake = new FakeRunpod();
        await fake.Call(HttpMethod.Patch, "state", new JsonObject { ["placeable"] = new JsonArray("A") });
        var ggen = await GGenSession.OpenAsync(new GGenOptions { BinaryDir = _bin, Runpod = new GGenRunpodOptions { Gpu = ["A"], Name = "crash" } }, Token);
        using (var process = Process.GetProcessById(ggen.ProcessId))
        {
            process.Kill();
        }
        await ggen.CloseAsync();
        Assert.Single(await fake.Pods());
        await Task.Delay(1500, Token);
        var stopped = await GGenSession.StopInstancesAsync(["crash"], options: new GGenOptions { BinaryDir = _bin }, cancellationToken: Token);
        Assert.Equal("crash", Assert.Single(stopped).Name);
        Assert.Empty(await fake.Pods());
    }

    [Fact]
    public async Task AThrowingProvisionProgressFailsOpenAndThePodIsStopped()
    {
        await using var fake = new FakeRunpod();
        await fake.Call(HttpMethod.Patch, "state", new JsonObject { ["placeable"] = new JsonArray("A") });
        var thrown = new InvalidOperationException("from ProvisionProgress");
        var options = new GGenOptions
        {
            BinaryDir = _bin,
            Runpod = new GGenRunpodOptions { Gpu = ["A"] },
            ProvisionProgress = new Reporter<GGenProvision>(_ => throw thrown),
        };
        var e = await Assert.ThrowsAsync<InvalidOperationException>(() => GGenSession.OpenAsync(options, Token));
        Assert.Same(thrown, e);
        for (var i = 0; i < 100 && (await fake.Pods()).Count > 0; i++)
        {
            await Task.Delay(100, Token);
        }
        Assert.Empty(await fake.Pods());
    }

    [Fact]
    public async Task OptionsOfAnotherModeOrOutOfRangeAreInputInvalidOnTheirField()
    {
        GGenRunpodOptions A() => new() { Gpu = ["A"] };
        var invalid = new (GGenOptions Options, string Field)[]
        {
            (new() { Runpod = A(), ModelDirs = { _dirs.NewDir() } }, "modelDir"),
            (new() { Runpod = A(), Url = "http://x" }, "url"),
            (new() { Runpod = A(), Engine = "fake" }, "engine"),
            (new() { Runpod = new() { Gpu = ["A"], Name = "Bad" } }, "runpod.name"),
            (new() { Runpod = new() { Gpu = ["A"], Name = "ok\n" } }, "runpod.name"),
            (new() { Runpod = new() }, "runpod.gpu"),
            (new() { Runpod = new() { Gpu = ["A", ""] } }, "runpod.gpu"),
            (new() { Runpod = new() { Gpu = ["A"], ContainerDisk = 0 } }, "runpod.containerDisk"),
            (new() { Runpod = new() { Gpu = ["A"], UnusedTimeout = 59 } }, "runpod.unusedTimeout"),
            (new() { ProvisionProgress = new Reporter<GGenProvision>(_ => { }) }, "onProvision"),
            (new() { Url = "http://x", ProvisionProgress = new Reporter<GGenProvision>(_ => { }) }, "onProvision"),
        };
        foreach (var (options, field) in invalid)
        {
            options.BinaryDir = _bin;
            var e = await Support.Code(GGenSession.OpenAsync(options, Token), GGenErrorCode.InputInvalid);
            Assert.Equal(field, e.Field);
        }
        var stop = await Support.Code(GGenSession.StopInstancesAsync(["ok", "Bad"], options: new GGenOptions { BinaryDir = _bin }, cancellationToken: Token), GGenErrorCode.InputInvalid);
        Assert.Equal("names", stop.Field);
        var newline = await Support.Code(GGenSession.StopInstancesAsync(["ok\n"], options: new GGenOptions { BinaryDir = _bin }, cancellationToken: Token), GGenErrorCode.InputInvalid);
        Assert.Equal("names", newline.Field);
    }

    [Fact]
    public async Task CancellingAnOpenWhileThePodStartsStopsThePod()
    {
        await using var fake = new FakeRunpod();
        await fake.Call(HttpMethod.Patch, "state", new JsonObject { ["placeable"] = new JsonArray("A"), ["startingReads"] = 1000000 });
        using var cancel = CancellationTokenSource.CreateLinkedTokenSource(Token);
        var options = new GGenOptions
        {
            BinaryDir = _bin,
            Runpod = new GGenRunpodOptions { Gpu = ["A"], Name = "cancelled" },
            ProvisionProgress = new Reporter<GGenProvision>(p =>
            {
                if (p.Status is "starting" or "waiting")
                {
                    cancel.Cancel();
                }
            }),
        };
        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => GGenSession.OpenAsync(options, cancel.Token));
        Assert.Empty(await fake.Pods());
    }
}
