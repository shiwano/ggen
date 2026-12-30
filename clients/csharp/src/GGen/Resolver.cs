using System.Runtime.ExceptionServices;

namespace GGen;

internal sealed record BinaryOptions(string? BinaryDir, bool PruneBinaries, bool Download, IProgress<GGenDownloadProgress>? OnDownload, string? Releases, TimeSpan? IdleTimeout = null);

internal sealed record Resolved(string Path, GGenBackend Backend);

/// <summary>Chooses the backend and makes its binary ready, for one call.</summary>
internal sealed class Resolver
{
    private readonly string _root;
    private readonly string _binaryDir;
    private readonly bool _pruneBinaries;
    private readonly bool _download;
    private readonly IProgress<GGenDownloadProgress>? _onDownload;
    private readonly string _releases;
    private readonly TimeSpan _idleTimeout;
    private readonly string _version;
    private readonly string _platform;
    private readonly CancellationToken _ct;
    private Manifest? _merged;

    private Resolver(BinaryOptions o, CancellationToken ct)
    {
        _root = o.BinaryDir ?? Binary.DefaultBinaryDir(Environment.GetEnvironmentVariable);
        _binaryDir = Path.Combine(_root, GGenVersion.Server);
        _pruneBinaries = o.PruneBinaries;
        _download = o.Download;
        _onDownload = o.OnDownload;
        _releases = o.Releases ?? Binary.ReleasesUrl;
        _idleTimeout = o.IdleTimeout ?? Binary.IdleTimeout;
        _version = GGenVersion.Server;
        _platform = Os.Platform() ?? throw Binary.Unavailable($"unsupported platform {System.Runtime.InteropServices.RuntimeInformation.OSDescription}-{System.Runtime.InteropServices.RuntimeInformation.ProcessArchitecture}");
        _ct = ct;
    }

    /// <summary>The ggen executable of <paramref name="backend"/>, null for auto, downloading it unless download is off.</summary>
    public static async Task<Resolved> Resolve(BinaryOptions o, GGenBackend? backend, CancellationToken ct)
    {
        var r = new Resolver(o, ct);
        try
        {
            return await r.Choose(backend).ConfigureAwait(false);
        }
        catch (HandlerFailure e)
        {
            ExceptionDispatchInfo.Capture(e.Thrown).Throw();
            throw;
        }
        catch (Exception e) when (e is not OperationCanceledException || !ct.IsCancellationRequested)
        {
            throw r.AsError(e);
        }
    }

    /// <summary>Lists the devices of the backends this machine can run.</summary>
    public static async Task<List<GGenDevice>> ListDevices(BinaryOptions o, CancellationToken ct)
    {
        var r = new Resolver(o, ct);
        try
        {
            return await r.FindDevices().ConfigureAwait(false);
        }
        catch (HandlerFailure e)
        {
            ExceptionDispatchInfo.Capture(e.Thrown).Throw();
            throw;
        }
        catch (Exception e) when (e is not OperationCanceledException || !ct.IsCancellationRequested)
        {
            throw r.AsError(e);
        }
    }

    private GGenException AsError(Exception e) => Binary.AsError(e, _binaryDir);

    private BinaryOptions Options(bool download) => new(_root, _pruneBinaries, download, download ? _onDownload : null, _releases, _idleTimeout);

    private Manifest? Known() => Binary.SavedManifest(_binaryDir, _version);

    private string Key(GGenBackend backend) => $"{_platform}-{Backends.Name(backend)}";

    private async Task<Manifest> MergedManifest()
    {
        if (_merged != null)
        {
            return _merged;
        }
        var release = await Binary.ReleaseManifest(_binaryDir, _version, _releases, _ct).ConfigureAwait(false);
        var merged = new Manifest { Version = _version };
        foreach (var source in new[] { release, Known() })
        {
            if (source == null)
            {
                continue;
            }
            foreach (var (key, entry) in source.Archives)
            {
                merged.Archives[key] = entry;
            }
            foreach (var (key, entry) in source.Probes)
            {
                merged.Probes[key] = entry;
            }
        }
        _merged = merged;
        return merged;
    }

    private async Task<Resolved> Choose(GGenBackend? requested)
    {
        if (_download)
        {
            Binary.RemoveAbandoned(_binaryDir, _platform);
        }
        GGenBackend backend;
        if (requested is { } b)
        {
            backend = b;
        }
        else
        {
            (GGenBackend, bool) found;
            try
            {
                found = await Detect(remote: false).ConfigureAwait(false);
            }
            catch (Exception e) when (_download && e is not HandlerFailure && (e is not OperationCanceledException || !_ct.IsCancellationRequested))
            {
                found = await Detect(remote: true).ConfigureAwait(false);
            }
            var (chosen, missing) = found;
            if (missing)
            {
                await MergedManifest().ConfigureAwait(false);
                chosen = (await Detect(remote: true).ConfigureAwait(false)).Item1;
            }
            backend = chosen;
        }
        var path = await Ensure(backend).ConfigureAwait(false);
        return new Resolved(path, backend);
    }

    private async Task<string> Ensure(GGenBackend backend)
    {
        var path = Binary.Executable(_binaryDir, _platform, backend);
        var key = Key(backend);
        if (File.Exists(path))
        {
            var expected = Known()?.Archives.TryGetValue(key, out var entry) == true ? entry.Sha256 : null;
            switch (expected == null ? null : Binary.HoldsDigest(Path.Combine(_binaryDir, key), expected))
            {
                case null:
                    await Binary.CheckVersion(path, _version, _ct).ConfigureAwait(false);
                    break;
                case false:
                    throw Binary.Unavailable($"{Path.Combine(_binaryDir, key)} holds another archive than the manifest of {_version}; remove it");
            }
            return path;
        }
        if (!_download)
        {
            throw Binary.Unavailable($"{path} not found and download is false");
        }
        var source = Known() ?? new Manifest();
        if (!source.Archives.ContainsKey(key))
        {
            source = await MergedManifest().ConfigureAwait(false);
        }
        await Binary.Install(source, _binaryDir, _platform, backend, _onDownload, _idleTimeout, _ct).ConfigureAwait(false);
        if (_pruneBinaries)
        {
            Binary.PruneVersions(_root, _version);
        }
        return path;
    }

    private List<GGenBackend> Installed()
    {
        var prefix = $"{_platform}-";
        var found = new List<GGenBackend>();
        IEnumerable<string> entries;
        try
        {
            entries = Directory.EnumerateDirectories(_binaryDir).ToList();
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            return found;
        }
        foreach (var entry in entries)
        {
            var name = Path.GetFileName(entry);
            if (name.StartsWith(prefix, StringComparison.Ordinal)
                && Backends.Parse(name.Substring(prefix.Length)) is { } backend
                && File.Exists(Binary.Executable(_binaryDir, _platform, backend)))
            {
                found.Add(backend);
            }
        }
        return found;
    }

    /// <summary>The backend auto chooses, and whether a better one may be missing from the saved manifest.</summary>
    private async Task<(GGenBackend, bool)> Detect(bool remote)
    {
        if (_platform == "darwin-arm64")
        {
            return (GGenBackend.Metal, false);
        }
        var installed = Installed();
        Manifest? source = null;
        var unreachable = "";
        var consulted = false;
        if (_download)
        {
            var local = Known();
            if (!remote && local != null)
            {
                source = local;
            }
            else if (remote || !Backends.AutoOrder.Any(installed.Contains))
            {
                consulted = true;
                try
                {
                    source = await MergedManifest().ConfigureAwait(false);
                }
                catch (Exception e) when (e is not OperationCanceledException || !_ct.IsCancellationRequested)
                {
                    unreachable = $" ({e.Message})";
                }
            }
        }
        source ??= new Manifest();
        bool InArchives(GGenBackend b) => source.Archives.ContainsKey(Key(b));
        var candidates = Backends.AutoOrder.Where(b => installed.Contains(b) || InArchives(b)).ToList();
        if (candidates.Count == 0)
        {
            var place = _binaryDir;
            if (_download)
            {
                place += $" or the manifest of {_version}";
            }
            throw Binary.Unavailable($"no ggen binary for {_platform} in {place}{unreachable}");
        }
        if ((consulted || !_download) && candidates is [GGenBackend.Cpu])
        {
            return (GGenBackend.Cpu, false);
        }

        var order = candidates.Where(b => b == GGenBackend.Cpu)
            .Concat(candidates.Where(b => b != GGenBackend.Cpu && installed.Contains(b)))
            .Concat(candidates.Where(b => b != GGenBackend.Cpu && !installed.Contains(b)))
            .ToList();
        var hasProbe = source.Probes.TryGetValue(_platform, out var probe);
        var listers = order.Where(b => !hasProbe || installed.Contains(b))
            .Select(b => (Backend: (GGenBackend?)b, Probe: (Entry?)null))
            .ToList();
        if (hasProbe && order.Any(b => !installed.Contains(b)))
        {
            listers.Add((null, probe));
        }

        var failures = new List<string>();
        foreach (var (backend, probeEntry) in listers)
        {
            var name = backend is { } b ? Backends.Name(b) : "ggen-probe";
            List<GGenDevice> listed;
            try
            {
                listed = backend is { } lister
                    ? await Binary.Devices(await Ensure(lister).ConfigureAwait(false), _ct).ConfigureAwait(false)
                    : await Binary.ProbeDevices(await Binary.EnsureProbe(_binaryDir, _platform, probeEntry!, _idleTimeout, _ct).ConfigureAwait(false), _ct).ConfigureAwait(false);
            }
            catch (Exception e) when (e is not HandlerFailure && (e is not OperationCanceledException || !_ct.IsCancellationRequested))
            {
                failures.Add($"{name}: {e.Message}");
                continue;
            }
            bool Lists(GGenBackend b) => listed.Any(d => d.Backend == b);
            var first = candidates.Cast<GGenBackend?>().FirstOrDefault(b => Lists(b!.Value));
            if (first is { } chosen)
            {
                var better = Backends.AutoOrder.TakeWhile(b => b != chosen);
                var missing = _download && !consulted && better.Any(b => Lists(b) && !installed.Contains(b) && !InArchives(b));
                return (chosen, missing);
            }
            failures.Add($"{name}: none of {string.Join(", ", candidates.Select(Backends.Name))} has a device");
            break;
        }
        throw Binary.Unavailable($"no ggen backend for {_platform} runs here ({string.Join("; ", failures)})");
    }

    /// <summary>
    /// Runs <c>ggen devices</c> with the first binary in binaryDir that runs, the fallback's first,
    /// else with ggen-probe, else, when the manifest has none for the platform,
    /// with the downloaded fallback: Metal on macOS arm64, CPU elsewhere.
    /// </summary>
    private async Task<List<GGenDevice>> FindDevices()
    {
        var fallback = Backends.Relay(_platform);
        var installed = new[] { fallback }.Concat(Backends.All.Where(b => b != fallback))
            .Where(b => File.Exists(Binary.Executable(_binaryDir, _platform, b)))
            .ToList();
        var tried = installed.Select(Backends.Name).ToList();
        var errors = new List<Exception>();
        foreach (var backend in installed)
        {
            try
            {
                var resolved = await Resolve(Options(false), backend, _ct).ConfigureAwait(false);
                return await Binary.Devices(resolved.Path, _ct).ConfigureAwait(false);
            }
            catch (Exception e) when (e is not OperationCanceledException || !_ct.IsCancellationRequested)
            {
                errors.Add(e);
            }
        }
        Manifest? source;
        try
        {
            source = Binary.SavedManifest(_binaryDir, _version);
        }
        catch (GGenException)
        {
            source = null;
        }
        if (source == null && _download)
        {
            try
            {
                source = await Binary.ReleaseManifest(_binaryDir, _version, _releases, _ct).ConfigureAwait(false);
            }
            catch (Exception e) when (e is not OperationCanceledException || !_ct.IsCancellationRequested)
            {
            }
        }
        var hasProbe = source != null && source.Probes.ContainsKey(_platform);
        if (source != null && source.Probes.TryGetValue(_platform, out var probe)
            && (_download || File.Exists(Binary.ProbePath(_binaryDir, _platform, probe))))
        {
            tried.Add("ggen-probe");
            try
            {
                var path = await Binary.EnsureProbe(_binaryDir, _platform, probe, _idleTimeout, _ct).ConfigureAwait(false);
                return await Binary.ProbeDevices(path, _ct).ConfigureAwait(false);
            }
            catch (Exception e) when (e is not OperationCanceledException || !_ct.IsCancellationRequested)
            {
                errors.Add(e);
            }
        }
        if (!hasProbe && _download && !installed.Contains(fallback))
        {
            tried.Add(Backends.Name(fallback));
            try
            {
                var r = new Resolver(Options(true), _ct);
                Resolved resolved;
                try
                {
                    resolved = await r.Choose(fallback).ConfigureAwait(false);
                }
                catch (Exception e) when (e is not HandlerFailure && (e is not OperationCanceledException || !_ct.IsCancellationRequested))
                {
                    throw r.AsError(e);
                }
                return await Binary.Devices(resolved.Path, _ct).ConfigureAwait(false);
            }
            catch (Exception e) when (e is not HandlerFailure && (e is not OperationCanceledException || !_ct.IsCancellationRequested))
            {
                errors.Add(e);
            }
        }
        switch (errors.Count)
        {
            case 0:
                throw Binary.Unavailable($"no ggen binary for {_platform} in {_binaryDir} and download is false");
            case 1:
                throw errors[0];
            default:
                var code = errors[^1] is GGenException last ? last.Code : GGenErrorCode.BinaryUnavailable;
                var parts = tried.Zip(errors, (name, e) => $"{name}: {e.Message}");
                throw new GGenException(code, string.Join("; ", parts));
        }
    }
}
