using System.Diagnostics;
using System.IO.Compression;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace GGen;

/// <summary>A backend of the ggen binary.</summary>
public enum GGenBackend
{
    Cpu,
    Cuda,
    Rocm,
    Vulkan,
    Metal,
}

/// <summary>A device of a backend, as <c>ggen devices</c> lists it. Memory is in bytes.</summary>
public sealed record GGenDevice(GGenBackend Backend, int Index, string Name, long MemoryTotal);

/// <summary>The progress of downloading the binary of <see cref="Backend"/>, in bytes.</summary>
public sealed record GGenDownloadProgress(GGenBackend Backend, long Completed, long Total);

internal static class Os
{
    public static readonly bool IsWindows = RuntimeInformation.IsOSPlatform(OSPlatform.Windows);

    /// <summary><paramref name="path"/> made absolute; an empty one stays, for the session to refuse with its field.</summary>
    public static string FullPath(string path) => path.Length == 0 ? path : Path.GetFullPath(path);

    public static string? Platform()
    {
        var arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.X64 => "x86_64",
            Architecture.Arm64 => "arm64",
            _ => null,
        };
        var os = IsWindows ? "windows"
            : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "darwin"
            : RuntimeInformation.IsOSPlatform(OSPlatform.Linux) ? "linux"
            : null;
        return os == null || arch == null ? null : $"{os}-{arch}";
    }

    public static void SetMode(string path, int mode)
    {
#if NET7_0_OR_GREATER
        if (!OperatingSystem.IsWindows())
        {
            File.SetUnixFileMode(path, (UnixFileMode)mode);
        }
#else
        if (IsWindows)
        {
            return;
        }
        if (Chmod(path, (uint)mode) != 0)
        {
            throw new IOException($"chmod {path}: errno {Marshal.GetLastWin32Error()}");
        }
#endif
    }

#if !NET7_0_OR_GREATER
    [DllImport("libc", EntryPoint = "chmod", SetLastError = true)]
    private static extern int Chmod(string path, uint mode);
#endif
}

internal static class Backends
{
    public static readonly GGenBackend[] All = [GGenBackend.Cpu, GGenBackend.Cuda, GGenBackend.Rocm, GGenBackend.Vulkan, GGenBackend.Metal];

    /// <summary>The backends auto tries, in order.</summary>
    public static readonly GGenBackend[] AutoOrder = [GGenBackend.Cuda, GGenBackend.Rocm, GGenBackend.Vulkan, GGenBackend.Cpu];

    public static string Name(GGenBackend backend) => backend switch
    {
        GGenBackend.Cuda => "cuda",
        GGenBackend.Rocm => "rocm",
        GGenBackend.Vulkan => "vulkan",
        GGenBackend.Metal => "metal",
        _ => "cpu",
    };

    public static GGenBackend? Parse(string? name) => name switch
    {
        "cpu" => GGenBackend.Cpu,
        "cuda" => GGenBackend.Cuda,
        "rocm" => GGenBackend.Rocm,
        "vulkan" => GGenBackend.Vulkan,
        "metal" => GGenBackend.Metal,
        _ => null,
    };

    /// <summary>The platform's lightest binary, for a session that runs no engine.</summary>
    public static GGenBackend Relay(string platform) => platform == "darwin-arm64" ? GGenBackend.Metal : GGenBackend.Cpu;
}

/// <summary>A failure while resolving the binary that is not a <see cref="GGenException"/>; it becomes <see cref="GGenErrorCode.BinaryUnavailable"/>.</summary>
internal sealed class ResolveFailure(string message) : Exception(message);

/// <summary>What onDownload threw, which ends the resolution as it is.</summary>
internal sealed class HandlerFailure(Exception thrown) : Exception(thrown.Message, thrown)
{
    public Exception Thrown => InnerException!;
}

internal sealed record Entry(string Url, string Sha256, double Size);

internal sealed class Manifest
{
    public string Version { get; init; } = "";

    public Dictionary<string, Entry> Archives { get; init; } = [];

    public Dictionary<string, Entry> Probes { get; init; } = [];
}

internal static class Binary
{
    public const string ReleasesUrl = "https://github.com/shiwano/ggen/releases/download";
    public const string ManifestName = "manifest.json";
    public const string ArchiveDigest = ".archive-sha256";

    private static readonly UTF8Encoding StrictUtf8 = new(encoderShouldEmitUTF8Identifier: false, throwOnInvalidBytes: true);
    private static readonly Regex VersionName = new(@"^[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.+-]+)?\z", RegexOptions.CultureInvariant);
    /// <summary>How long a download may receive nothing.</summary>
    public static readonly TimeSpan IdleTimeout = TimeSpan.FromSeconds(60);
    private static readonly HttpClient Http = new(new HttpClientHandler { AllowAutoRedirect = true, MaxAutomaticRedirections = 5 })
    {
        Timeout = Timeout.InfiniteTimeSpan,
    };

    public static GGenException Unavailable(string message) => new(GGenErrorCode.BinaryUnavailable, message);

    /// <summary>The failure as a <see cref="GGenException"/>, with <paramref name="context"/> unless it already is one.</summary>
    public static GGenException AsError(Exception e, string context) =>
        e as GGenException ?? Unavailable($"{context}: {e.Message}");

    public static string DefaultBinaryDir(Func<string, string?> env)
    {
        string? Set(string name) => env(name) is { Length: > 0 } value ? value : null;
        if (Set("GGEN_BINARY_DIR") is { } dir)
        {
            return dir;
        }
        var baseDir = Set("XDG_CACHE_HOME");
        if (baseDir == null)
        {
            var home = Set(Os.IsWindows ? "USERPROFILE" : "HOME")
                ?? throw Unavailable("no home directory for the default binaryDir");
            baseDir = Path.Combine(home, ".cache");
        }
        return Path.Combine(baseDir, "ggen", "bin");
    }

    private static readonly TimeSpan Abandoned = TimeSpan.FromHours(1);

    /// <summary>Removes the temporary directories of downloads to <paramref name="binaryDir"/> that wrote nothing for an hour, ignoring a failure.</summary>
    public static void RemoveAbandoned(string binaryDir, string platform)
    {
        try
        {
            foreach (var temp in new DirectoryInfo(binaryDir).GetDirectories($".{platform}-*"))
            {
                try
                {
                    var last = temp.LastWriteTimeUtc;
                    var archive = new FileInfo(Path.Combine(temp.FullName, "archive.zip"));
                    if (archive.Exists && archive.LastWriteTimeUtc > last)
                    {
                        last = archive.LastWriteTimeUtc;
                    }
                    if (DateTime.UtcNow - last > Abandoned && !temp.Attributes.HasFlag(FileAttributes.ReparsePoint))
                    {
                        temp.Delete(recursive: true);
                    }
                }
                catch (Exception e) when (e is IOException or UnauthorizedAccessException)
                {
                }
            }
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
        }
    }

    /// <summary>Removes the directories of the other versions in <paramref name="root"/>, ignoring a failure to remove one.</summary>
    public static void PruneVersions(string root, string version)
    {
        IEnumerable<string> dirs;
        try
        {
            dirs = Directory.EnumerateDirectories(root).ToList();
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            return;
        }
        foreach (var dir in dirs)
        {
            var name = Path.GetFileName(dir);
            if (name == version || !VersionName.IsMatch(name))
            {
                continue;
            }
            try
            {
                Directory.Delete(dir, recursive: true);
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException)
            {
            }
        }
    }

    public static string Executable(string binaryDir, string platform, GGenBackend backend) =>
        Path.Combine(binaryDir, $"{platform}-{Backends.Name(backend)}", "bin", Os.IsWindows ? "ggen.exe" : "ggen");

    public static Manifest ParseManifest(byte[] text, string origin)
    {
        JsonDocument doc;
        try
        {
            StrictUtf8.GetCharCount(text);
            doc = JsonDocument.Parse(text);
        }
        catch (Exception e) when (e is JsonException or DecoderFallbackException)
        {
            throw new ResolveFailure($"{origin}: {e.Message}");
        }
        using (doc)
        {
            var root = doc.RootElement;
            if (Json.OptString(root, "version") is not { } version || !Json.TryGet(root, "archives", out var archives) || archives.ValueKind != JsonValueKind.Object)
            {
                throw new ResolveFailure($"{origin}: not a manifest");
            }
            Dictionary<string, Entry> Entries(JsonElement raw)
            {
                var entries = new Dictionary<string, Entry>();
                if (raw.ValueKind != JsonValueKind.Object)
                {
                    return entries;
                }
                foreach (var p in raw.EnumerateObject())
                {
                    var url = Json.OptString(p.Value, "url");
                    var sha256 = Json.OptString(p.Value, "sha256");
                    var size = Json.OptDouble(p.Value, "size");
                    if (url == null || sha256 == null || size is not > 0 || !IsHexDigest(sha256)
                        || !(url.StartsWith("http://", StringComparison.Ordinal) || url.StartsWith("https://", StringComparison.Ordinal)))
                    {
                        throw new ResolveFailure($"{origin}: invalid entry {p.Name}");
                    }
                    entries[p.Name] = new Entry(url, sha256, size.Value);
                }
                return entries;
            }
            return new Manifest
            {
                Version = version,
                Archives = Entries(archives),
                Probes = Json.TryGet(root, "probes", out var probes) ? Entries(probes) : [],
            };
        }
    }

    private static bool IsHexDigest(string text) => text.Length == 64 && text.All(Uri.IsHexDigit);

    private static bool Readable(byte[] text)
    {
        try
        {
            ParseManifest(text, ManifestName);
            return true;
        }
        catch (ResolveFailure)
        {
            return false;
        }
    }

    /// <summary><c>&lt;binaryDir&gt;/manifest.json</c>, or null when it is absent or unreadable; one of another version is refused.</summary>
    public static Manifest? SavedManifest(string binaryDir, string version)
    {
        byte[] text;
        try
        {
            text = File.ReadAllBytes(Path.Combine(binaryDir, ManifestName));
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            return null;
        }
        Manifest manifest;
        try
        {
            manifest = ParseManifest(text, ManifestName);
        }
        catch (ResolveFailure)
        {
            return null;
        }
        if (manifest.Version != version)
        {
            throw Unavailable($"{binaryDir} holds the binaries of ggen {manifest.Version}, not {version}; use another binaryDir");
        }
        return manifest;
    }

    /// <summary>The manifest of the release of <paramref name="version"/>, saved as <c>&lt;binaryDir&gt;/manifest.json</c> when none is there.</summary>
    public static async Task<Manifest> ReleaseManifest(string binaryDir, string version, string releases, CancellationToken ct)
    {
        var url = $"{releases}/v{version}/{ManifestName}";
        byte[] text;
        Manifest manifest;
        try
        {
            using var buffer = new MemoryStream();
            await HttpGet(url, (chunk, n) => buffer.Write(chunk, 0, n), IdleTimeout, ct).ConfigureAwait(false);
            text = buffer.ToArray();
            manifest = ParseManifest(text, url);
            if (manifest.Version != version)
            {
                throw new ResolveFailure($"version {manifest.Version}, expected {version}");
            }
        }
        catch (Exception e) when (e is not OperationCanceledException || !ct.IsCancellationRequested)
        {
            throw Unavailable($"{url}: {e.Message}");
        }
        SaveManifest(binaryDir, text);
        SavedManifest(binaryDir, version);
        return manifest;
    }

    /// <summary>Writes <paramref name="text"/> as <c>&lt;binaryDir&gt;/manifest.json</c> unless a readable one is there.</summary>
    private static void SaveManifest(string binaryDir, byte[] text)
    {
        var path = Path.Combine(binaryDir, ManifestName);
        try
        {
            if (Readable(File.ReadAllBytes(path)))
            {
                return;
            }
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
        }
        Directory.CreateDirectory(binaryDir);
        var temp = Path.Combine(binaryDir, $".{ManifestName}.{Guid.NewGuid():N}");
        File.WriteAllBytes(temp, text);
        try
        {
            Replace(temp, path);
        }
        catch
        {
            TryDelete(temp);
            throw;
        }
    }

    private static void Replace(string source, string target)
    {
#if NET5_0_OR_GREATER
        File.Move(source, target, overwrite: true);
#else
        if (File.Exists(target))
        {
            File.Replace(source, target, null);
        }
        else
        {
            File.Move(source, target);
        }
#endif
    }

    private static void TryDelete(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
        }
    }

    public static async Task CheckVersion(string binary, string version, CancellationToken ct)
    {
        var text = Encoding.UTF8.GetString(await Run(binary, ["--version"], ct).ConfigureAwait(false));
        var words = text.Split((char[]?)null, StringSplitOptions.RemoveEmptyEntries);
        var actual = words.Length > 0 ? words[^1] : "";
        if (actual != version)
        {
            throw Unavailable($"{binary} is ggen {actual}, not {version}; use another binaryDir");
        }
    }

    /// <summary><c>ggen bundle</c> run by <paramref name="runner"/> with the release manifest of this version.</summary>
    public static async Task PlaceBinaries(BinaryOptions runner, GGenBackend runnerBackend, string platform, IEnumerable<GGenBackend> backends, string binaryDir, CancellationToken ct)
    {
        var args = new List<string> { "bundle", "--binary-dir", binaryDir, "--platform", platform };
        foreach (var backend in backends)
        {
            args.AddRange(["--backend", Backends.Name(backend)]);
        }
        args.AddRange(["--manifest", $"{runner.Releases ?? ReleasesUrl}/v{GGenVersion.Server}/{ManifestName}"]);
        var resolved = await Resolver.Resolve(runner, runnerBackend, ct).ConfigureAwait(false);
        try
        {
            await Run(resolved.Path, [.. args], ct).ConfigureAwait(false);
        }
        catch (GGenException e) when (e.Stderr is { } stderr)
        {
            var message = e.Message;
            if (stderr.Trim().Length > 0)
            {
                message = stderr.Trim().Split('\n')[^1].Trim();
                if (message.StartsWith("Error: ", StringComparison.Ordinal))
                {
                    message = message.Substring("Error: ".Length);
                }
            }
            throw new GGenException(GGenErrorCode.BinaryUnavailable, message, stderr: stderr);
        }
    }

    private static async Task<byte[]> Run(string binary, string[] args, CancellationToken ct)
    {
        var (code, output, stderr) = await Exec(binary, args, null, ct).ConfigureAwait(false);
        if (code != 0)
        {
            throw new GGenException(GGenErrorCode.ProcessExited, $"{string.Join(" ", [binary, .. args])} exited with {code}", stderr: stderr);
        }
        return output;
    }

    /// <summary>Runs <paramref name="binary"/> to its exit, giving its exit code, stdout and last stderr.</summary>
    public static async Task<(int Code, byte[] Stdout, string Stderr)> Exec(string binary, string[] args, IDictionary<string, string>? env, CancellationToken ct)
    {
        var info = new ProcessStartInfo(binary)
        {
            UseShellExecute = false,
            RedirectStandardInput = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            CreateNoWindow = true,
        };
        Processes.AddArguments(info, args);
        if (env != null)
        {
            info.Environment.Remove("GGEN_API_KEY");
            foreach (var (name, value) in env)
            {
                info.Environment[name] = value;
            }
        }
        Process process;
        try
        {
            process = await Processes.Start(info, ct).ConfigureAwait(false);
        }
        catch (Exception e) when (e is not OperationCanceledException)
        {
            throw new GGenException(GGenErrorCode.ProcessExited, $"{string.Join(" ", [binary, .. args])}: {e.Message}");
        }
        using (process)
        {
            process.StandardInput.Close();
            using var kill = ct.Register(() => Processes.Kill(process));
            var stdout = Processes.ReadAll(process.StandardOutput.BaseStream);
            var stderr = Processes.ReadAll(process.StandardError.BaseStream);
            var output = await stdout.ConfigureAwait(false);
            var error = await stderr.ConfigureAwait(false);
            await Processes.WaitForExit(process).ConfigureAwait(false);
            ct.ThrowIfCancellationRequested();
            var tail = Encoding.UTF8.GetString(error, Math.Max(0, error.Length - 8192), Math.Min(error.Length, 8192));
            return (process.ExitCode, output, tail);
        }
    }

    public static async Task<List<GGenDevice>> Devices(string binary, CancellationToken ct) =>
        ParseDevices(await Run(binary, ["devices"], ct).ConfigureAwait(false));

    public static async Task<List<GGenDevice>> ProbeDevices(string probe, CancellationToken ct) =>
        ParseDevices(await Run(probe, [], ct).ConfigureAwait(false));

    private static List<GGenDevice> ParseDevices(byte[] text)
    {
        try
        {
            using var doc = JsonDocument.Parse(text);
            if (!Json.TryGet(doc.RootElement, "devices", out var devices) || devices.ValueKind != JsonValueKind.Array)
            {
                throw new ResolveFailure("no devices in the output");
            }
            return devices.EnumerateArray().Select(d => new GGenDevice(
                Backends.Parse(Json.OptString(d, "backend")) ?? throw new ResolveFailure($"unknown backend {Json.OptString(d, "backend")}"),
                Json.Int(d, "index"),
                Json.String(d, "name"),
                Json.Long(d, "memoryTotal"))).ToList();
        }
        catch (JsonException e)
        {
            throw new ResolveFailure(e.Message);
        }
    }

    public static string ProbePath(string binaryDir, string platform, Entry entry) =>
        Path.Combine(binaryDir, $"{platform}-probe", entry.Sha256.ToLowerInvariant() + (Os.IsWindows ? ".exe" : ""));

    /// <summary>Downloads ggen-probe unless it is there.</summary>
    public static async Task<string> EnsureProbe(string binaryDir, string platform, Entry entry, TimeSpan idleTimeout, CancellationToken ct)
    {
        var path = ProbePath(binaryDir, platform, entry);
        if (File.Exists(path))
        {
            return path;
        }
        var dir = Path.GetDirectoryName(path)!;
        Directory.CreateDirectory(dir);
        var temp = Path.Combine(dir, $".{Guid.NewGuid():N}");
        try
        {
            try
            {
                await FetchArchive(entry, temp, _ => { }, idleTimeout, ct).ConfigureAwait(false);
            }
            catch (Exception e) when (e is not OperationCanceledException || !ct.IsCancellationRequested)
            {
                throw AsError(e, entry.Url);
            }
            Os.SetMode(temp, 0b111_101_101);
            try
            {
                File.Move(temp, path);
            }
            catch (IOException) when (File.Exists(path))
            {
            }
        }
        finally
        {
            TryDelete(temp);
        }
        return path;
    }

    private static string RecordedDigest(string dir)
    {
        try
        {
            return File.ReadAllText(Path.Combine(dir, ArchiveDigest)).Trim().ToLowerInvariant();
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            return "";
        }
    }

    public static bool? HoldsDigest(string dir, string sha256)
    {
        try
        {
            return string.Equals(File.ReadAllText(Path.Combine(dir, ArchiveDigest)).Trim(), sha256, StringComparison.OrdinalIgnoreCase);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            return null;
        }
    }

    public static async Task Install(Manifest source, string binaryDir, string platform, GGenBackend backend, IProgress<GGenDownloadProgress>? onDownload, TimeSpan idleTimeout, CancellationToken ct)
    {
        var key = $"{platform}-{Backends.Name(backend)}";
        if (!source.Archives.TryGetValue(key, out var entry))
        {
            throw Unavailable($"no archive for {key} in the manifest of {source.Version}");
        }
        var dest = Path.Combine(binaryDir, key);
        Directory.CreateDirectory(binaryDir);
        var temp = Path.Combine(binaryDir, $".{key}-{Guid.NewGuid():N}");
        Directory.CreateDirectory(temp);
        try
        {
            await InstallInto(entry, temp, dest, platform, backend, onDownload, idleTimeout, ct).ConfigureAwait(false);
        }
        finally
        {
            try
            {
                Directory.Delete(temp, recursive: true);
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException)
            {
            }
        }
    }

    private static async Task InstallInto(Entry entry, string temp, string dest, string platform, GGenBackend backend, IProgress<GGenDownloadProgress>? onDownload, TimeSpan idleTimeout, CancellationToken ct)
    {
        var key = $"{platform}-{Backends.Name(backend)}";
        var archive = Path.Combine(temp, "archive.zip");
        var total = (long)entry.Size;
        try
        {
            await FetchArchive(entry, archive, completed =>
            {
                try
                {
                    onDownload?.Report(new GGenDownloadProgress(backend, completed, total));
                }
                catch (Exception e)
                {
                    throw new HandlerFailure(e);
                }
            }, idleTimeout, ct).ConfigureAwait(false);
            Extract(archive, Path.Combine(temp, key));
        }
        catch (Exception e) when (e is not HandlerFailure && (e is not OperationCanceledException || !ct.IsCancellationRequested))
        {
            throw AsError(e, entry.Url);
        }
        var exe = Executable(temp, platform, backend);
        if (!File.Exists(exe))
        {
            throw Unavailable($"{entry.Url}: no ggen executable in the archive");
        }
        Os.SetMode(exe, 0b111_101_101);
        File.WriteAllText(Path.Combine(temp, key, ArchiveDigest), entry.Sha256 + "\n");
        try
        {
            Directory.Move(Path.Combine(temp, key), dest);
        }
        catch (IOException e)
        {
            if (!File.Exists(Executable(Path.GetDirectoryName(dest)!, platform, backend)))
            {
                throw Unavailable($"{dest} exists without the ggen executable; remove it ({e.Message})");
            }
            if (RecordedDigest(dest) != entry.Sha256.ToLowerInvariant())
            {
                throw Unavailable($"{dest} holds another archive than {entry.Url}; remove it");
            }
        }
    }

    private static readonly TimeSpan DownloadInterval = TimeSpan.FromMilliseconds(250);

    private static async Task FetchArchive(Entry entry, string path, Action<long> progress, TimeSpan idleTimeout, CancellationToken ct)
    {
        using var sha = IncrementalHash.CreateHash(HashAlgorithmName.SHA256);
        long completed = 0;
        var reported = (Stopwatch?)null;
        long reportedBytes = 0;
        using (var file = new FileStream(path, FileMode.Create, FileAccess.Write, FileShare.None))
        {
            await HttpGet(entry.Url, (chunk, n) =>
            {
                sha.AppendData(chunk, 0, n);
                file.Write(chunk, 0, n);
                completed += n;
                if (reported == null || reported.Elapsed >= DownloadInterval)
                {
                    reported = Stopwatch.StartNew();
                    reportedBytes = completed;
                    progress(completed);
                }
            }, idleTimeout, ct).ConfigureAwait(false);
            if (reportedBytes != completed)
            {
                progress(completed);
            }
            file.Flush(flushToDisk: true);
        }
        var actual = Hex(sha.GetHashAndReset());
        if (actual != entry.Sha256.ToLowerInvariant())
        {
            throw Unavailable($"{entry.Url}: SHA-256 {actual} does not match {entry.Sha256}");
        }
    }

    public static string Hex(byte[] bytes)
    {
        var builder = new StringBuilder(bytes.Length * 2);
        foreach (var b in bytes)
        {
            builder.Append(b.ToString("x2", System.Globalization.CultureInfo.InvariantCulture));
        }
        return builder.ToString();
    }

    /// <summary>Passes the body of a successful GET to <paramref name="sink"/> in chunks, following redirects.</summary>
    private static async Task HttpGet(string url, Action<byte[], int> sink, TimeSpan idleTimeout, CancellationToken ct)
    {
        using var timeout = CancellationTokenSource.CreateLinkedTokenSource(ct);
        timeout.CancelAfter(idleTimeout);
        try
        {
            using var response = await Http.GetAsync(url, HttpCompletionOption.ResponseHeadersRead, timeout.Token).ConfigureAwait(false);
            var status = (int)response.StatusCode;
            if (status is < 200 or >= 300)
            {
                throw new ResolveFailure($"HTTP {status}");
            }
            using var body = await response.Content.ReadAsStreamAsync().ConfigureAwait(false);
            var buffer = new byte[64 << 10];
            while (true)
            {
                timeout.CancelAfter(idleTimeout);
                var n = await body.ReadAsync(buffer, 0, buffer.Length, timeout.Token).ConfigureAwait(false);
                timeout.CancelAfter(Timeout.InfiniteTimeSpan);
                if (n == 0)
                {
                    return;
                }
                sink(buffer, n);
            }
        }
        catch (OperationCanceledException) when (!ct.IsCancellationRequested)
        {
            throw new ResolveFailure("timed out");
        }
        catch (HttpRequestException e)
        {
            throw new ResolveFailure(e.Message);
        }
    }

    private static void Extract(string archive, string dest)
    {
        string Context(string message) => $"{archive}: {message}";
        ZipArchive zip;
        try
        {
            zip = ZipFile.OpenRead(archive);
        }
        catch (InvalidDataException e)
        {
            throw new ResolveFailure(Context(e.Message));
        }
        using (zip)
        {
            foreach (var entry in zip.Entries)
            {
                var name = entry.FullName;
                var parts = name.Split('/');
                if (name.Contains('\\') || name.StartsWith("/", StringComparison.Ordinal) || parts.Any(p => p == ".." || p.Contains(':')))
                {
                    throw new ResolveFailure(Context($"unsafe entry {name}"));
                }
                var target = parts.Aggregate(dest, Path.Combine);
                try
                {
                    if (name.EndsWith("/", StringComparison.Ordinal))
                    {
                        Directory.CreateDirectory(target);
                        continue;
                    }
                    Directory.CreateDirectory(Path.GetDirectoryName(target)!);
                    using (var input = entry.Open())
                    using (var output = new FileStream(target, FileMode.Create, FileAccess.Write, FileShare.None))
                    {
                        input.CopyTo(output);
                    }
                    var mode = (entry.ExternalAttributes >> 16) & 0b111_111_111;
                    Os.SetMode(target, mode == 0 ? 0b110_100_100 : mode);
                }
                catch (Exception e) when (e is IOException or InvalidDataException or UnauthorizedAccessException)
                {
                    throw new ResolveFailure(Context($"{name}: {e.Message}"));
                }
            }
        }
    }
}
