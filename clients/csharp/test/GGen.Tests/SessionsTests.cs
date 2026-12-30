using System.Diagnostics;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;

namespace GGen.Tests;

/// <summary>Runs <c>tests/conformance/sessions.json</c>.</summary>
public sealed class SessionsTests : IAsyncDisposable
{
    private readonly Dirs _dirs = new();
    private readonly string _bin;
    private readonly string _dir;
    private readonly List<GGenSession> _sessions = [];
    private readonly List<GGenServer> _servers = [];
    private (CancellationTokenSource Cancel, Task Done)? _started;

    public SessionsTests()
    {
        _bin = _dirs.BinaryDir();
        _dir = _dirs.NewDir();
    }

    public async ValueTask DisposeAsync()
    {
        for (var i = _sessions.Count - 1; i >= 0; i--)
        {
            await _sessions[i].CloseAsync();
        }
        for (var i = _servers.Count - 1; i >= 0; i--)
        {
            await _servers[i].CloseAsync();
        }
        _started?.Cancel.Dispose();
        _dirs.Dispose();
    }

    private static CancellationToken Token => TestContext.Current.CancellationToken;

    private static readonly JsonElement Cases = JsonDocument.Parse(File.ReadAllBytes(Path.Combine(Support.Root, "tests/conformance/sessions.json"))).RootElement.GetProperty("cases");

    public static TheoryData<string> CaseNames() => [.. Cases.EnumerateArray().Select(c => c.GetProperty("name").GetString()!)];

    [Theory]
    [MemberData(nameof(CaseNames))]
    public async Task Conformance(string name)
    {
        var c = Cases.EnumerateArray().First(c => c.GetProperty("name").GetString() == name);
        var i = 0;
        foreach (var raw in c.GetProperty("steps").EnumerateArray())
        {
            var text = raw.GetRawText()
                .Replace("{dir}", JsonEncodedText.Encode(_dir).ToString(), StringComparison.Ordinal)
                .Replace("{url}", _servers.LastOrDefault()?.Url, StringComparison.Ordinal);
            using var step = JsonDocument.Parse(text);
            await Check(step.RootElement, $"step {i++}");
        }
    }

    private async Task Check(JsonElement step, string at)
    {
        var expect = step.TryGetProperty("expect", out var e) ? e : default;
        object? outcome = null;
        try
        {
            outcome = await Act(step);
            Assert.False(Has(expect, "error", out _) || Has(expect, "cancelled", out _), $"{at}: expected a failure");
        }
        catch (GGenException error) when (Has(expect, "cancelled", out _))
        {
            Assert.True(error.Code == GGenErrorCode.Cancelled, $"{at}: {error}");
        }
        catch (GGenException error) when (Has(expect, "error", out var want))
        {
            Assert.True(want.GetProperty("code").GetString() == ErrorCodes.Name(error.Code), $"{at}: {error}");
            if (want.TryGetProperty("field", out var field))
            {
                Assert.Equal(field.GetString(), error.Field);
            }
            if (want.TryGetProperty("stderr", out var stderr))
            {
                Assert.Matches(new Regex(stderr.GetString()!), error.Stderr);
            }
        }
        if (Has(expect, "url", out var url))
        {
            Assert.Matches(new Regex(url.GetString()!), Assert.IsType<GGenServer>(outcome).Url);
        }
        if (Has(expect, "outputs", out var outputs))
        {
            var failures = new List<string>();
            await ConformanceTests.CheckOutputs(failures, Assert.IsType<GGenRawResult>(outcome), outputs);
            Assert.True(failures.Count == 0, $"{at}: {string.Join("; ", failures)}");
        }
        if (Has(expect, "expires", out _))
        {
            var waited = Stopwatch.StartNew();
            foreach (var path in Assert.IsType<GGenRawResult>(outcome).Outputs.Values.SelectMany(ConformanceTests.Files).Select(f => f.Path).ToList())
            {
                while (File.Exists(path))
                {
                    Assert.True(waited.Elapsed < TimeSpan.FromSeconds(30), $"{at}: {path} outlived OutputTtl");
                    await Task.Delay(50, Token);
                }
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

    private T With<T>(T options, JsonElement spec)
        where T : GGenLocalOptions
    {
        options.BinaryDir = _bin;
        options.Device = Int(spec, "device");
        if (Has(spec, "modelDir", out var dirs))
        {
            options.ModelDirs = [.. dirs.EnumerateArray().Select(d => d.GetString()!)];
        }
        if (Str(spec, "url") == null)
        {
            options.Backend = GGenBackend.Cpu;
            options.Engine = "fake";
            if (options.ModelDirs.Count == 0)
            {
                options.ModelDirs = [Path.Combine(_dir, "models")];
            }
        }
        return options;
    }

    private Task<GGenRawResult> Run(JsonElement job, IProgress<GGenProgress>? progress, CancellationToken ct)
    {
        var request = new GGenRawRequest(job.GetProperty("kind").GetString()!)
        {
            Inputs = (JsonObject)ConformanceTests.ResolveInputs(job.GetProperty("inputs"))!,
            Components = Has(job, "components", out var components) ? (JsonObject)JsonNode.Parse(components.GetRawText())! : null,
        };
        return _sessions[^1].RunAsync(request, new GGenJobOptions { Id = Str(job, "id"), Progress = progress }, ct);
    }

    private async Task<object?> Act(JsonElement step)
    {
        if (Has(step, "write", out var write))
        {
            foreach (var p in write.EnumerateObject())
            {
                var path = Path.Combine(_dir, p.Name);
                Directory.CreateDirectory(Path.GetDirectoryName(path)!);
                await File.WriteAllTextAsync(path, p.Value.GetString(), Token);
            }
            return null;
        }
        if (Has(step, "serve", out var serve))
        {
            var options = With(new GGenServeOptions { Host = Str(serve, "host"), ApiKey = Str(serve, "apiKey") }, serve);
            _servers.Add(await GGenSession.ServeAsync(options, Token));
            return _servers[^1];
        }
        if (Has(step, "open", out var open))
        {
            var options = With(new GGenOptions { Url = Str(open, "url"), ApiKey = Str(open, "apiKey"), OutputTtl = Int(open, "outputTtl") }, open);
            _sessions.Add(await GGenSession.OpenAsync(options, Token));
            return null;
        }
        if (Has(step, "run", out var run))
        {
            return await Run(run, null, Token);
        }
        if (Has(step, "start", out var start))
        {
            var cancel = new CancellationTokenSource();
            var running = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
            var done = Run(start, new Reporter<GGenProgress>(p =>
            {
                if (p.Fraction != null)
                {
                    running.TrySetResult();
                }
            }), cancel.Token);
            _started = (cancel, done);
            if (await Task.WhenAny(running.Task, done) == done)
            {
                await done;
                Assert.Fail("the job ended");
            }
            return null;
        }
        if (Has(step, "cancel", out _))
        {
            var (cancel, done) = _started!.Value;
            await cancel.CancelAsync();
            await Assert.ThrowsAnyAsync<OperationCanceledException>(() => done);
            return null;
        }
        if (Has(step, "kill", out var kill))
        {
            using var process = Process.GetProcessById(kill.GetString() == "server" ? _servers[^1].ProcessId : _sessions[^1].ProcessId);
            process.Kill();
            await process.WaitForExitAsync(Token);
            return null;
        }
        if (Has(step, "close", out _))
        {
            var last = _sessions[^1];
            _sessions.RemoveAt(_sessions.Count - 1);
            await last.CloseAsync();
            return null;
        }
        if (Has(step, "closeServer", out _))
        {
            await _servers[^1].CloseAsync();
            return null;
        }
        if (Has(step, "waitServer", out _))
        {
            await _servers[^1].Exited;
            return null;
        }
        throw new InvalidOperationException($"no action in {step}");
    }
}
