using System.Diagnostics;
using System.IO.Compression;
using System.Net;
using System.Net.Sockets;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;

namespace GGen.Tests;

/// <summary>Runs <c>tests/conformance/binaries.json</c> against the binary resolution.</summary>
public class BinariesTests
{
    /// <summary>The release server of the cases.</summary>
    private sealed class Release : IDisposable
    {
        private readonly TcpListener _listener = new(IPAddress.Loopback, 0);
        private readonly object _gate = new();
        private (int Status, byte[] Body)? _manifest;
        private readonly List<string> _requests = [];

        public Release(IReadOnlyDictionary<string, byte[]> files)
        {
            Files = files;
            _listener.Start();
            Url = $"http://127.0.0.1:{((IPEndPoint)_listener.LocalEndpoint).Port}";
            _ = Serve();
        }

        public string Url { get; }

        public IReadOnlyDictionary<string, byte[]> Files { get; }

        public (int Status, byte[] Body)? Manifest
        {
            set
            {
                lock (_gate)
                {
                    _manifest = value;
                }
            }
        }

        public List<string> TakeRequests()
        {
            lock (_gate)
            {
                var requests = _requests.ToList();
                _requests.Clear();
                return requests;
            }
        }

        private async Task Serve()
        {
            while (true)
            {
                TcpClient client;
                try
                {
                    client = await _listener.AcceptTcpClientAsync();
                }
                catch (Exception e) when (e is ObjectDisposedException or SocketException)
                {
                    return;
                }
                using (client)
                {
                    try
                    {
                        await Respond(client.GetStream());
                    }
                    catch (IOException)
                    {
                    }
                }
            }
        }

        private async Task Respond(NetworkStream stream)
        {
            var reader = new StreamReader(stream, Encoding.ASCII, leaveOpen: true);
            var line = await reader.ReadLineAsync() ?? "";
            while (!string.IsNullOrEmpty(await reader.ReadLineAsync()))
            {
            }
            var path = line.Split(' ').ElementAtOrDefault(1) ?? "";
            var stalled = path.StartsWith("/stalled/", StringComparison.Ordinal);
            (int Status, byte[] Body) response;
            lock (_gate)
            {
                _requests.Add(path);
                if (path == $"/v{GGenVersion.Server}/manifest.json")
                {
                    response = _manifest ?? (404, []);
                }
                else if (path.StartsWith("/status/", StringComparison.Ordinal))
                {
                    response = (int.Parse(path["/status/".Length..]), []);
                }
                else
                {
                    response = Files.TryGetValue(stalled ? "/archives/" + path["/stalled/".Length..] : path, out var file) ? (200, file) : (404, []);
                }
            }
            var head = $"HTTP/1.1 {response.Status} Status\r\nContent-Length: {response.Body.Length}\r\nConnection: close\r\n\r\n";
            await stream.WriteAsync(Encoding.ASCII.GetBytes(head));
            if (stalled)
            {
                await stream.WriteAsync(response.Body.AsMemory(0, response.Body.Length / 2));
                _ = await stream.ReadAsync(new byte[1]);
                return;
            }
            await stream.WriteAsync(response.Body);
        }

        public JsonObject Entry(JsonElement spec, Func<string, string> path)
        {
            if (spec.ValueKind == JsonValueKind.Object && spec.TryGetProperty("status", out var status))
            {
                return new() { ["url"] = $"{Url}/status/{status.GetInt32()}", ["sha256"] = new string('0', 64), ["size"] = 1 };
            }
            JsonElement stalled = default;
            var stalls = spec.ValueKind == JsonValueKind.Object && spec.TryGetProperty("stalled", out stalled);
            var name = (spec.ValueKind == JsonValueKind.String ? spec : stalls ? stalled : spec.GetProperty("archive")).GetString()!;
            var body = Files[path(name)];
            var digest = spec.ValueKind == JsonValueKind.Object && spec.TryGetProperty("sha256", out var sha) ? sha.GetString() : Convert.ToHexStringLower(SHA256.HashData(body));
            return new() { ["url"] = Url + (stalls ? $"/stalled/{name}.zip" : path(name)), ["sha256"] = digest, ["size"] = body.Length };
        }

        public JsonObject ManifestOf(JsonElement spec, string platform)
        {
            var archives = new JsonObject();
            if (spec.TryGetProperty("archives", out var a))
            {
                foreach (var p in a.EnumerateObject())
                {
                    archives[$"{platform}-{p.Name}"] = Entry(p.Value, name => $"/archives/{name}.zip");
                }
            }
            var manifest = new JsonObject
            {
                ["version"] = spec.TryGetProperty("version", out var v) ? v.GetString() : GGenVersion.Server,
                ["archives"] = archives,
            };
            if (spec.TryGetProperty("probe", out var probe) && probe.ValueKind == JsonValueKind.String)
            {
                manifest["probes"] = new JsonObject { [platform] = Entry(probe, name => $"/binaries/{name}") };
            }
            return manifest;
        }

        public void Dispose() => _listener.Stop();
    }

    private static string ShellQuote(string text) => "'" + text.Replace("'", "'\\''") + "'";

    private static byte[] Script(JsonElement binary)
    {
        var lines = new List<string> { "#!/bin/sh" };
        if (binary.TryGetProperty("probe", out var probe) && probe.ValueKind == JsonValueKind.True)
        {
            lines.Add("[ $# -eq 0 ] || exit 2");
        }
        if (binary.TryGetProperty("exit", out var exit))
        {
            lines.Add($"exit {exit.GetInt32()}");
        }
        var version = binary.TryGetProperty("version", out var v) ? v.GetString() : GGenVersion.Server;
        var devices = new JsonArray();
        if (binary.TryGetProperty("devices", out var listed))
        {
            foreach (var b in listed.EnumerateArray())
            {
                devices.Add(new JsonObject { ["backend"] = b.GetString(), ["index"] = 0, ["name"] = b.GetString(), ["memoryTotal"] = 1 });
            }
        }
        lines.Add($"[ \"$1\" = --version ] && {{ echo \"ggen {version}\"; exit; }}");
        if (binary.TryGetProperty("print", out var print))
        {
            lines.Add($"echo {ShellQuote(print.GetString()!)}");
        }
        else if (binary.TryGetProperty("session", out var session))
        {
            lines.Add("[ \"$1\" = session ] || exit 2");
            lines.AddRange(session.GetProperty("start").EnumerateArray().Select(l => $"printf '%s\\n' {ShellQuote(JsonNode.Parse(l.GetRawText())?.ToJsonString() ?? "null")}"));
            if (session.TryGetProperty("reply", out var reply))
            {
                foreach (var answer in reply.EnumerateArray())
                {
                    lines.Add("read -r line");
                    lines.AddRange(answer.EnumerateArray().Select(l => $"printf '%s\\n' {ShellQuote(JsonNode.Parse(l.GetRawText())?.ToJsonString() ?? "null")}"));
                }
            }
        }
        else
        {
            lines.Add($"echo '{new JsonObject { ["devices"] = devices }.ToJsonString()}'");
        }
        return Encoding.UTF8.GetBytes(string.Join("\n", lines) + "\n");
    }

    private static Dictionary<string, byte[]> FilesOf(JsonElement fixtures)
    {
        var binaries = fixtures.GetProperty("binaries");
        var files = binaries.EnumerateObject().ToDictionary(p => $"/binaries/{p.Name}", p => Script(p.Value));
        foreach (var archive in fixtures.GetProperty("archives").EnumerateObject())
        {
            using var buffer = new MemoryStream();
            using (var zip = new ZipArchive(buffer, ZipArchiveMode.Create, leaveOpen: true))
            {
                foreach (var entry in archive.Value.EnumerateObject())
                {
                    var file = zip.CreateEntry(entry.Name, CompressionLevel.Optimal);
                    var (mode, data) = entry.Value.ValueKind == JsonValueKind.String
                        ? (0b111_101_101, Script(binaries.GetProperty(entry.Value.GetString()!)))
                        : entry.Value.TryGetProperty("random", out var random)
                            ? (0b110_100_100, Encoding.UTF8.GetBytes(Convert.ToHexStringLower(RandomNumberGenerator.GetBytes((random.GetInt32() + 1) / 2))[..random.GetInt32()]))
                            : (0b110_100_100, Encoding.UTF8.GetBytes(entry.Value.GetProperty("text").GetString()!));
                    file.ExternalAttributes = (0b1000 << 28) | (mode << 16);
                    using var stream = file.Open();
                    stream.Write(data);
                }
            }
            files[$"/archives/{archive.Name}.zip"] = buffer.ToArray();
        }
        return files;
    }

    [Fact]
    public async Task Cases()
    {
        Assert.SkipWhen(Support.IsWindows, "the binaries are shell scripts");
        using var fixtures = JsonDocument.Parse(File.ReadAllBytes(Path.Combine(Support.Root, "tests/conformance/binaries.json")));
        var platform = Support.Platform;
        var files = FilesOf(fixtures.RootElement);
        using var runnerDirs = new Dirs();
        var runner = runnerDirs.BinaryDir();
        foreach (var c in fixtures.RootElement.GetProperty("cases").EnumerateArray())
        {
            var name = c.GetProperty("name").GetString();
            if (c.TryGetProperty("skip", out var skip) && skip.EnumerateArray().Any(p => platform.StartsWith(p.GetString()!, StringComparison.Ordinal)))
            {
                continue;
            }
            using var release = new Release(files);
            using var dirs = new Dirs();
            var dir = dirs.NewDir();
            var i = 0;
            var sessions = new List<GGenSession>();
            try
            {
                foreach (var raw in c.GetProperty("steps").EnumerateArray())
                {
                    var text = raw.GetRawText()
                        .Replace("{platform}", platform, StringComparison.Ordinal)
                        .Replace("{version}", GGenVersion.Server, StringComparison.Ordinal)
                        .Replace("{binaryDir}", JsonEncodedText.Encode(dir).ToString(), StringComparison.Ordinal);
                    using var step = JsonDocument.Parse(text);
                    var failure = await RunStep(release, step.RootElement, dir, platform, runner, sessions);
                    Assert.True(failure == null, $"{name}: step {i}: {failure}");
                    i++;
                }
            }
            finally
            {
                for (var j = sessions.Count - 1; j >= 0; j--)
                {
                    await sessions[j].CloseAsync();
                }
            }
        }
    }

    private static GGenModel Model(JsonElement m)
    {
        if (m.ValueKind == JsonValueKind.String)
        {
            return m.GetString()!;
        }
        var model = new GGenModel(m.GetProperty("kind").GetString()!);
        if (m.TryGetProperty("components", out var components))
        {
            model.Components = components.EnumerateObject().ToDictionary(p => p.Name, p => GGenComponentWithLoras.Read(p.Value));
        }
        return model;
    }

    private static async Task<string?> RunStep(Release release, JsonElement step, string dir, string platform, string runner, List<GGenSession> sessions)
    {
        if (step.TryGetProperty("release", out var spec))
        {
            release.Manifest = spec.TryGetProperty("status", out var status)
                ? (status.GetInt32(), [])
                : (200, Encoding.UTF8.GetBytes(release.ManifestOf(spec, platform).ToJsonString()));
        }
        var versionDir = Path.Combine(dir, GGenVersion.Server);
        if (step.TryGetProperty("save", out var save))
        {
            Directory.CreateDirectory(versionDir);
            File.WriteAllText(Path.Combine(versionDir, "manifest.json"), release.ManifestOf(save, platform).ToJsonString());
        }
        if (step.TryGetProperty("write", out var write))
        {
            foreach (var p in write.EnumerateObject())
            {
                var path = Path.Combine(dir, p.Name);
                Directory.CreateDirectory(Path.GetDirectoryName(path)!);
                File.WriteAllText(path, p.Value.GetString());
            }
        }
        if (step.TryGetProperty("remove", out var remove))
        {
            var path = Path.Combine(dir, remove.GetString()!);
            if (Directory.Exists(path))
            {
                Directory.Delete(path, recursive: true);
            }
            else
            {
                File.Delete(path);
            }
        }
        if (step.TryGetProperty("age", out var age))
        {
            foreach (var p in age.EnumerateObject())
            {
                var path = Path.Combine(dir, p.Name);
                var at = DateTime.UtcNow.AddSeconds(-p.Value.GetInt32());
                if (Directory.Exists(path))
                {
                    Directory.SetLastWriteTimeUtc(path, at);
                }
                else
                {
                    File.SetLastWriteTimeUtc(path, at);
                }
            }
        }
        release.TakeRequests();

        var reports = new List<GGenDownloadProgress>();
        var reportedAt = new List<double>();
        var clock = Stopwatch.StartNew();
        var thrown = new GGenException(GGenErrorCode.Internal, "thrown by onDownload");
        BinaryOptions Options(JsonElement s) => new(
            dir,
            !s.TryGetProperty("pruneBinaries", out var prune) || prune.ValueKind != JsonValueKind.False,
            !s.TryGetProperty("download", out var d) || d.ValueKind != JsonValueKind.False,
            new Reporter<GGenDownloadProgress>(p =>
            {
                if (s.TryGetProperty("throw", out var t) && t.ValueKind == JsonValueKind.True)
                {
                    throw thrown;
                }
                reports.Add(p);
                reportedAt.Add(clock.Elapsed.TotalMilliseconds);
            }),
            release.Url,
            s.TryGetProperty("idleTimeout", out var idle) ? TimeSpan.FromMilliseconds(idle.GetInt32()) : null);
        object? outcome = null;
        GGenException? error = null;
        Exception? other = null;
        try
        {
            if (step.TryGetProperty("resolve", out var resolve))
            {
                var backend = resolve.TryGetProperty("backend", out var b) && b.GetString() != "auto" ? Backends.Parse(b.GetString()) : null;
                outcome = await Resolver.Resolve(Options(resolve), backend, CancellationToken.None);
            }
            else if (step.TryGetProperty("listDevices", out var list))
            {
                outcome = await Resolver.ListDevices(Options(list), CancellationToken.None);
            }
            else if (step.TryGetProperty("open", out var open))
            {
                sessions.Add(await GGenSession.OpenAsync(new GGenOptions
                {
                    BinaryDir = dir,
                    Backend = Backends.Parse(open.GetProperty("backend").GetString()),
                    Releases = release.Url,
                }));
            }
            else if (step.TryGetProperty("instances", out _))
            {
                await GGenSession.ListInstancesAsync(new GGenOptions { BinaryDir = dir });
            }
            else if (step.TryGetProperty("run", out var job))
            {
                var request = new GGenRawRequest(job.GetProperty("kind").GetString()!)
                {
                    Inputs = (JsonObject)JsonNode.Parse(job.GetProperty("inputs").GetRawText())!,
                };
                outcome = await sessions[^1].RunAsync(request, new GGenJobOptions { Id = job.GetProperty("id").GetString() });
            }
            else if (step.TryGetProperty("bundle", out var bundle))
            {
                using var modelDirs = new Dirs();
                var options = new GGenBundleOptions
                {
                    Platform = bundle.TryGetProperty("platform", out var p) ? p.GetString() : null,
                    ModelDirs = { modelDirs.NewDir() },
                    Verify = bundle.TryGetProperty("verify", out var v) && v.GetBoolean(),
                };
                if (bundle.TryGetProperty("models", out var models))
                {
                    options.Models = models.EnumerateArray().Select(Model).ToList();
                }
                if (bundle.TryGetProperty("backends", out var backends))
                {
                    options.Backends = backends.EnumerateArray().Select(b => Backends.Parse(b.GetString())!.Value).ToList();
                    options.BinaryDir = dir;
                }
                await GGenSession.BundleAsync(options, new BundleRunner(runner, GGenBackend.Cpu, release.Url, "fake"), CancellationToken.None);
            }
            else if (step.TryGetProperty("defaultBinaryDir", out var def))
            {
                var env = def.TryGetProperty("env", out var e) ? e : default;
                outcome = Binary.DefaultBinaryDir(name =>
                    env.ValueKind == JsonValueKind.Object && env.TryGetProperty(name, out var value)
                        ? value.ValueKind == JsonValueKind.String ? value.GetString() : null
                        : Environment.GetEnvironmentVariable(name));
            }
        }
        catch (GGenException e)
        {
            error = e;
        }
        catch (Exception e)
        {
            other = e;
        }

        var expect = step.TryGetProperty("expect", out var x) ? x : default;
        JsonElement Expect(string key) => expect.ValueKind == JsonValueKind.Object && expect.TryGetProperty(key, out var v) ? v : default;
        if (Expect("thrown").ValueKind == JsonValueKind.True)
        {
            if (!ReferenceEquals((object?)other ?? error, thrown))
            {
                return $"thrown: want what onDownload threw, got {(object?)other ?? error?.ToString() ?? "success"}";
            }
            error = null;
        }
        else if (other != null)
        {
            return other.ToString();
        }
        var wantError = Expect("error");
        if (error != null && wantError.ValueKind == JsonValueKind.Undefined)
        {
            return error.ToString();
        }
        if (error == null && other == null && wantError.ValueKind != JsonValueKind.Undefined)
        {
            return $"want {wantError}, got success";
        }
        if (error != null)
        {
            if (wantError.GetProperty("code").GetString() != ErrorCodes.Name(error.Code))
            {
                return $"code: want {wantError.GetProperty("code")}, got {error}";
            }
            if (wantError.TryGetProperty("message", out var pattern) && !Regex.IsMatch(error.Message, pattern.GetString()!))
            {
                return $"message \"{error.Message}\" does not match \"{pattern}\"";
            }
        }
        if (Expect("backend") is { ValueKind: JsonValueKind.String } backendWant
            && (outcome is not Resolved r || Backends.Name(r.Backend) != backendWant.GetString()))
        {
            return $"backend: want {backendWant}";
        }
        if (Expect("path") is { ValueKind: JsonValueKind.String } pathWant)
        {
            var got = outcome switch
            {
                Resolved r1 => r1.Path,
                string p => p,
                _ => "",
            };
            if (pathWant.GetString() != got)
            {
                return $"path: want {pathWant}, got {got}";
            }
            if (outcome is Resolved && !OperatingSystem.IsWindows() && (File.GetUnixFileMode(got) & UnixFileMode.UserExecute) == 0)
            {
                return $"{got} is not executable";
            }
        }
        if (Expect("devices") is { ValueKind: JsonValueKind.Array } devices)
        {
            var want = devices.EnumerateArray().Select(b => new GGenDevice(Backends.Parse(b.GetString())!.Value, 0, b.GetString()!, 1)).ToList();
            if (outcome is not List<GGenDevice> listed)
            {
                return "devices: none listed";
            }
            if (!listed.SequenceEqual(want))
            {
                return $"devices: want {string.Join(", ", want)}, got {string.Join(", ", listed)}";
            }
        }
        if (Expect("files") is { ValueKind: JsonValueKind.Object } expectedFiles)
        {
            foreach (var p in expectedFiles.EnumerateObject())
            {
                var path = Path.Combine(dir, p.Name);
                var data = File.Exists(path) ? File.ReadAllText(path) : "";
                if (data != p.Value.GetString())
                {
                    return $"{p.Name}: want {p.Value}, got \"{data}\"";
                }
            }
        }
        if (Expect("downloaded") is { ValueKind: JsonValueKind.String } archive)
        {
            var size = release.Files[$"/archives/{archive.GetString()}.zip"].Length;
            var downloaded = reports.LastOrDefault();
            if (downloaded is not { } d || d.Completed != size || d.Total != size)
            {
                return $"downloaded: want {size}, got {downloaded}";
            }
        }
        if (Expect("throttled").ValueKind == JsonValueKind.True)
        {
            if (reports.FirstOrDefault() is not { } first || first.Completed >= first.Total)
            {
                return $"throttled: the first report does not precede the end, got {reports.FirstOrDefault()}";
            }
            for (var i = 1; i < reports.Count - 1; i++)
            {
                var gap = reportedAt[i] - reportedAt[i - 1];
                if (gap < 250)
                {
                    return $"throttled: report {i} came {gap} ms after the one before";
                }
            }
        }
        if (Expect("requests") is { ValueKind: JsonValueKind.Array } requests)
        {
            var got = release.TakeRequests();
            var want = requests.EnumerateArray().Select(r => r.GetString()!).ToList();
            if (!want.SequenceEqual(got))
            {
                return $"requests: want {string.Join(", ", want)}, got {string.Join(", ", got)}";
            }
        }
        if (Expect("entries") is { ValueKind: JsonValueKind.Object } entries)
        {
            foreach (var p in entries.EnumerateObject())
            {
                var want = p.Value.EnumerateArray().Select(e => e.GetString()!).Order(StringComparer.Ordinal).ToList();
                var path = Path.Combine(dir, p.Name);
                var got = Directory.Exists(path)
                    ? Directory.EnumerateFileSystemEntries(path).Select(e => Path.GetFileName(e)).Order(StringComparer.Ordinal).ToList()
                    : [];
                if (!want.SequenceEqual(got))
                {
                    return $"entries {p.Name}: want {string.Join(", ", want)}, got {string.Join(", ", got)}";
                }
            }
        }
        if (Expect("saved") is { ValueKind: JsonValueKind.Object } saved)
        {
            var got = JsonNode.Parse(File.ReadAllText(Path.Combine(versionDir, "manifest.json")));
            var want = release.ManifestOf(saved, platform);
            if (!JsonNode.DeepEquals(got, want))
            {
                return $"saved: want {want.ToJsonString()}, got {got?.ToJsonString()}";
            }
        }
        return null;
    }
}
