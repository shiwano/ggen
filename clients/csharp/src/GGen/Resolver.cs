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

    /// <summary>Whether <paramref name="e"/> ends the call instead of failing one try.</summary>
    private bool Ends(Exception e) => e is HandlerFailure || (e is OperationCanceledException && _ct.IsCancellationRequested);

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
            catch (Exception e) when (_download && !Ends(e))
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

    /// <summary>A program that lists the devices.</summary>
    private sealed record Lister(string Name, Func<Task<List<GGenDevice>>> List);

    private sealed record ListerFailure(string Name, Exception Error)
    {
        public override string ToString() => $"{Name}: {Error.Message}";
    }

    /// <summary>The manifest auto chooses with, whether the release's was asked for, and why it is missing.</summary>
    private sealed record Source(Manifest Manifest, bool Consulted, string Unreachable = "");

    /// <summary>The devices of the first of <paramref name="listers"/> that runs, with its name; <paramref name="failures"/> gets those before it.</summary>
    private async Task<(string Name, List<GGenDevice> Devices)?> FirstDevices(IEnumerable<Lister> listers, List<ListerFailure> failures)
    {
        foreach (var (name, list) in listers)
        {
            try
            {
                return (name, await list().ConfigureAwait(false));
            }
            catch (Exception e) when (!Ends(e))
            {
                failures.Add(new(name, e));
            }
        }
        return null;
    }

    /// <summary>The backend auto chooses, and whether a better one may be missing from the saved manifest.</summary>
    private async Task<(GGenBackend, bool)> Detect(bool remote)
    {
        if (_platform == "darwin-arm64")
        {
            return (GGenBackend.Metal, false);
        }
        var installed = Installed();
        var source = await FindSource(remote, installed).ConfigureAwait(false);
        var candidates = Candidates(source, installed);
        var settled = source.Consulted || !_download;
        if (settled && candidates is [GGenBackend.Cpu])
        {
            return (GGenBackend.Cpu, false);
        }
        var failures = new List<ListerFailure>();
        if (await FirstDevices(Listers(candidates, installed, source.Manifest), failures).ConfigureAwait(false) is var (name, devices))
        {
            bool Lists(GGenBackend b) => devices.Any(d => d.Backend == b);
            if (candidates.Any(Lists))
            {
                var chosen = candidates.First(Lists);
                return (chosen, !settled && Backends.AutoOrder.TakeWhile(b => b != chosen).Any(Lists));
            }
            failures.Add(new(name, new ResolveFailure($"none of {string.Join(", ", candidates.Select(Backends.Name))} has a device")));
        }
        throw Binary.Unavailable($"no ggen backend for {_platform} runs here ({string.Join("; ", failures)})");
    }

    private async Task<Source> FindSource(bool remote, List<GGenBackend> installed)
    {
        if (!_download)
        {
            return new(new Manifest(), false);
        }
        var saved = Known();
        if (!remote && (saved != null || Backends.AutoOrder.Any(installed.Contains)))
        {
            return new(saved ?? new Manifest(), false);
        }
        try
        {
            return new(await MergedManifest().ConfigureAwait(false), true);
        }
        catch (Exception e) when (!Ends(e))
        {
            return new(new Manifest(), true, $" ({e.Message})");
        }
    }

    /// <summary>The backends that are installed or have an archive, best first.</summary>
    private List<GGenBackend> Candidates(Source source, List<GGenBackend> installed)
    {
        var candidates = Backends.AutoOrder.Where(b => installed.Contains(b) || source.Manifest.Archives.ContainsKey(Key(b))).ToList();
        if (candidates.Count > 0)
        {
            return candidates;
        }
        var place = _download ? $"{_binaryDir} or the manifest of {_version}" : _binaryDir;
        throw Binary.Unavailable($"no ggen binary for {_platform} in {place}{source.Unreachable}");
    }

    /// <summary>The candidates' binaries, cpu's first, then the installed ones; <c>ggen-probe</c> stands in for those not installed.</summary>
    private List<Lister> Listers(List<GGenBackend> candidates, List<GGenBackend> installed, Manifest manifest)
    {
        var order = candidates.OrderBy(b => b == GGenBackend.Cpu ? 0 : installed.Contains(b) ? 1 : 2).ToList();
        var probe = manifest.Probes.TryGetValue(_platform, out var entry) ? entry : null;
        var listers = order.Where(b => probe == null || installed.Contains(b))
            .Select(b => new Lister(Backends.Name(b), async () => await Binary.Devices(await Ensure(b).ConfigureAwait(false), _ct).ConfigureAwait(false)))
            .ToList();
        if (probe != null && listers.Count < order.Count)
        {
            listers.Add(ProbeLister(probe));
        }
        return listers;
    }

    private Lister ProbeLister(Entry probe) => new("ggen-probe", async () =>
    {
        var path = await Binary.EnsureProbe(_binaryDir, _platform, probe, _idleTimeout, _ct).ConfigureAwait(false);
        return await Binary.ProbeDevices(path, _ct).ConfigureAwait(false);
    });

    /// <summary>The binary of <paramref name="backend"/>, resolved on its own.</summary>
    private Lister ResolvedLister(GGenBackend backend, bool download) => new(Backends.Name(backend), async () =>
    {
        var resolver = new Resolver(Options(download), _ct);
        Resolved resolved;
        try
        {
            resolved = await resolver.Choose(backend).ConfigureAwait(false);
        }
        catch (Exception e) when (!Ends(e))
        {
            throw resolver.AsError(e);
        }
        return await Binary.Devices(resolved.Path, _ct).ConfigureAwait(false);
    });

    /// <summary>
    /// Runs <c>ggen devices</c> with the first binary in binaryDir that runs, the fallback's first,
    /// else with ggen-probe, else, when the manifest has none for the platform,
    /// with the downloaded fallback: Metal on macOS arm64, CPU elsewhere.
    /// </summary>
    private async Task<List<GGenDevice>> FindDevices()
    {
        var fallback = Backends.Relay(_platform);
        var installed = Backends.All.OrderBy(b => b != fallback)
            .Where(b => File.Exists(Binary.Executable(_binaryDir, _platform, b)))
            .ToList();
        var failures = new List<ListerFailure>();
        var found = await FirstDevices(installed.Select(b => ResolvedLister(b, false)), failures).ConfigureAwait(false)
            ?? await FirstDevices(await DownloadedListers(fallback, installed).ConfigureAwait(false), failures).ConfigureAwait(false);
        if (found is var (_, devices))
        {
            return devices;
        }
        switch (failures.Count)
        {
            case 0:
                throw Binary.Unavailable($"no ggen binary for {_platform} in {_binaryDir} and download is false");
            case 1:
                throw failures[0].Error;
            default:
                var code = failures[^1].Error is GGenException last ? last.Code : GGenErrorCode.BinaryUnavailable;
                throw new GGenException(code, string.Join("; ", failures));
        }
    }

    /// <summary>What lists the devices when no installed binary does.</summary>
    private async Task<List<Lister>> DownloadedListers(GGenBackend fallback, List<GGenBackend> installed)
    {
        Manifest? manifest = null;
        try
        {
            manifest = Known();
        }
        catch (GGenException)
        {
        }
        if (manifest == null && _download)
        {
            try
            {
                manifest = await Binary.ReleaseManifest(_binaryDir, _version, _releases, _ct).ConfigureAwait(false);
            }
            catch (Exception e) when (!Ends(e))
            {
            }
        }
        if (manifest != null && manifest.Probes.TryGetValue(_platform, out var probe))
        {
            return _download || File.Exists(Binary.ProbePath(_binaryDir, _platform, probe)) ? [ProbeLister(probe)] : [];
        }
        return _download && !installed.Contains(fallback) ? [ResolvedLister(fallback, true)] : [];
    }
}
