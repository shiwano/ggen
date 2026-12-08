using System.Text.Json;

namespace GGen;

/// <summary>The options of <see cref="GGenSession.OpenAsync(GGenOptions, CancellationToken)"/>.</summary>
public sealed class GGenOptions
{
    /// <summary>Each is passed as <c>--model-dir</c>. Empty takes the binary's default.</summary>
    public IList<string> ModelDirs { get; set; } = new List<string>();

    /// <summary>Where the binaries are, by default <c>~/.cache/ggen/bin/&lt;GGenVersion.Server&gt;</c>.</summary>
    public string? BinaryDir { get; set; }

    /// <summary>
    /// The backend. <c>null</c> runs the first of CUDA, ROCm, Vulkan and CPU that
    /// <see cref="GGenSession.ListDevicesAsync"/> lists, and Metal on macOS arm64.
    /// </summary>
    public GGenBackend? Backend { get; set; }

    /// <summary>The index of a device of the backend. <c>null</c> is 0.</summary>
    public int? Device { get; set; }

    /// <summary><c>false</c> downloads neither the binary nor weights; with <see cref="Url"/>, only the binary.</summary>
    public bool Download { get; set; } = true;

    /// <summary>The engine; <c>fake</c> runs jobs without an engine or weights.</summary>
    public string? Engine { get; set; }

    /// <summary>Passed to the process as <c>HF_TOKEN</c>.</summary>
    public string? HfToken { get; set; }

    /// <summary>Relays jobs to the <c>ggen serve</c> at this URL through the CPU binary, Metal's on macOS arm64.</summary>
    public string? Url { get; set; }

    /// <summary>The API key of the server of <see cref="Url"/>.</summary>
    public string? ApiKey { get; set; }

    /// <summary>Reports the download of the binary.</summary>
    public IProgress<GGenDownloadProgress>? DownloadProgress { get; set; }

    internal string? Releases { get; set; }

    internal BinaryOptions Binary() => new(BinaryDir, Download, DownloadProgress, Releases);
}

/// <summary>The options of <see cref="GGenSession.ServeAsync(GGenServeOptions, CancellationToken)"/>: those of a local session, and where to listen.</summary>
public sealed class GGenServeOptions
{
    /// <summary>Each is passed as <c>--model-dir</c>. Empty takes the binary's default.</summary>
    public IList<string> ModelDirs { get; set; } = new List<string>();

    /// <summary>Where the binaries are, by default <c>~/.cache/ggen/bin/&lt;GGenVersion.Server&gt;</c>.</summary>
    public string? BinaryDir { get; set; }

    /// <summary>
    /// The backend. <c>null</c> runs the first of CUDA, ROCm, Vulkan and CPU that
    /// <see cref="GGenSession.ListDevicesAsync"/> lists, and Metal on macOS arm64.
    /// </summary>
    public GGenBackend? Backend { get; set; }

    /// <summary>The index of a device of the backend. <c>null</c> is 0.</summary>
    public int? Device { get; set; }

    /// <summary><c>false</c> downloads neither the binary nor weights.</summary>
    public bool Download { get; set; } = true;

    /// <summary>The engine; <c>fake</c> runs jobs without an engine or weights.</summary>
    public string? Engine { get; set; }

    /// <summary>Passed to the process as <c>HF_TOKEN</c>.</summary>
    public string? HfToken { get; set; }

    /// <summary>Reports the download of the binary.</summary>
    public IProgress<GGenDownloadProgress>? DownloadProgress { get; set; }

    /// <summary><c>--host</c>: an IP address. <c>null</c> is <c>127.0.0.1</c>.</summary>
    public string? Host { get; set; }

    /// <summary><c>--port</c>. <c>null</c> is 0, a free port.</summary>
    public int? Port { get; set; }

    /// <summary>The bearer token every request must carry.</summary>
    public string? ApiKey { get; set; }

    internal GGenOptions Local() => new()
    {
        ModelDirs = ModelDirs,
        BinaryDir = BinaryDir,
        Backend = Backend,
        Device = Device,
        Download = Download,
        Engine = Engine,
        HfToken = HfToken,
        DownloadProgress = DownloadProgress,
    };
}

/// <summary>The options of <see cref="GGenSession.BundleAsync(GGenBundleOptions, CancellationToken)"/>: the binaries of a platform and the weights of models to ship with an app.</summary>
public sealed class GGenBundleOptions
{
    /// <summary>The models whose weights go to <see cref="ModelDirs"/>, each a kind with any components in place of its defaults. A kind string converts to one.</summary>
    public IList<GGenFetchRequest> Models { get; set; } = new List<GGenFetchRequest>();

    /// <summary>The platform of the binaries: <c>linux-x86_64</c>, <c>windows-x86_64</c> or <c>darwin-arm64</c>. <c>null</c> is this machine's.</summary>
    public string? Platform { get; set; }

    /// <summary>The backends whose binaries go to <see cref="BinaryDir"/>, given with it.</summary>
    public IList<GGenBackend> Backends { get; set; } = new List<GGenBackend>();

    /// <summary>Where the binaries go, given with <see cref="Backends"/>.</summary>
    public string? BinaryDir { get; set; }

    /// <summary>Each is passed as <c>--model-dir</c>. Empty takes the binary's default, <c>~/.cache/ggen/models</c>.</summary>
    public IList<string> ModelDirs { get; set; } = new List<string>();

    /// <summary>Passed to the process as <c>HF_TOKEN</c>.</summary>
    public string? HfToken { get; set; }

    /// <summary>Reports each progress of fetching a model.</summary>
    public IProgress<GGenBundleProgress>? Progress { get; set; }
}

/// <summary>The progress of fetching the weights of <see cref="Kind"/>.</summary>
public sealed record GGenBundleProgress(string Kind, GGenProgress Progress);

/// <summary>The binary that runs <see cref="GGenSession.BundleAsync(GGenBundleOptions, CancellationToken)"/>.</summary>
internal sealed record BundleRunner(string? BinaryDir, GGenBackend Backend, string? Releases, string? Engine);

/// <summary>The options of a job.</summary>
public sealed class GGenJobOptions
{
    /// <summary>The job ID, a random UUID by default. Resubmitting the ID of a finished job returns its result.</summary>
    public string? Id { get; set; }

    /// <summary>Reports each progress of the job.</summary>
    public IProgress<GGenProgress>? Progress { get; set; }

    /// <summary>Reports each line added to the job log.</summary>
    public IProgress<GGenLogRecord>? Log { get; set; }
}

/// <summary>
/// A job's status and the progress of its stage. <see cref="QueuePosition"/> is set while queued;
/// <see cref="Stage"/>, <see cref="Completed"/> and <see cref="Total"/> while running.
/// </summary>
public sealed record GGenProgress(string Status, int? QueuePosition = null, string? Stage = null, long Completed = 0, long Total = 0);

/// <summary>
/// A <c>ggen session</c> process. It lives until <see cref="CloseAsync"/> or <see cref="DisposeAsync"/>;
/// <see cref="Dispose"/> ends it without waiting.
/// </summary>
public sealed class GGenSession : IAsyncDisposable, IDisposable
{
    private readonly Session _session;
    private readonly Moves _moves = new();

    private GGenSession(Session session) => _session = session;

    /// <summary>The backend the session runs.</summary>
    public GGenBackend Backend => _session.Backend;

    /// <summary>The process ID of <c>ggen session</c>.</summary>
    public int ProcessId => _session.ProcessId;

    /// <summary>Opens a session with the default options.</summary>
    public static Task<GGenSession> OpenAsync(CancellationToken cancellationToken = default) =>
        OpenAsync(new GGenOptions(), cancellationToken);

    /// <summary>
    /// Downloads the binary unless it is there and starts a session. Cancelling stops the download
    /// and the start.
    /// </summary>
    public static async Task<GGenSession> OpenAsync(GGenOptions options, CancellationToken cancellationToken = default)
    {
        var relay = options.Url != null;
        var set = new (string Name, bool Set)[]
        {
            ("modelDir", options.ModelDirs.Count > 0),
            ("backend", options.Backend != null),
            ("device", options.Device != null),
            ("hfToken", options.HfToken != null),
            ("engine", options.Engine != null),
            ("apiKey", options.ApiKey != null),
        };
        var misplaced = set.Where(o => o.Set && relay == (o.Name != "apiKey")).Select(o => o.Name).ToList();
        if (misplaced.Count > 0)
        {
            var place = relay ? "without" : "with";
            throw new GGenException(GGenErrorCode.InputInvalid, $"{string.Join(", ", misplaced)}: only {place} url", misplaced[0]);
        }

        var backend = relay
            ? Backends.Relay(Os.Platform() ?? throw Binary.Unavailable("unsupported platform"))
            : options.Backend;
        var resolved = await Resolver.Resolve(options.Binary(), backend, cancellationToken).ConfigureAwait(false);
        var env = new Dictionary<string, string>();
        List<string> args;
        if (options.Url != null)
        {
            args = ["--url", options.Url];
            if (options.ApiKey != null)
            {
                args.AddRange(["--api-key-env", "GGEN_API_KEY"]);
                env["GGEN_API_KEY"] = options.ApiKey;
            }
        }
        else
        {
            args = LocalArgs(options, resolved.Backend, env);
        }
        var session = await Session.Start(resolved.Path, args, env, cancellationToken).ConfigureAwait(false);
        return new GGenSession(session);
    }

    /// <summary>Starts a <c>ggen serve</c> with the default options.</summary>
    public static Task<GGenServer> ServeAsync(CancellationToken cancellationToken = default) =>
        ServeAsync(new GGenServeOptions(), cancellationToken);

    /// <summary>
    /// Downloads the binary unless it is there and starts a <c>ggen serve</c>, returning once it listens.
    /// Cancelling stops the download and the start.
    /// </summary>
    public static async Task<GGenServer> ServeAsync(GGenServeOptions options, CancellationToken cancellationToken = default)
    {
        var local = options.Local();
        var resolved = await Resolver.Resolve(local.Binary(), local.Backend, cancellationToken).ConfigureAwait(false);
        var env = new Dictionary<string, string>();
        var args = LocalArgs(local, resolved.Backend, env);
        if (options.Host != null)
        {
            args.AddRange(["--host", options.Host]);
        }
        if (options.Port is { } port)
        {
            args.AddRange(["--port", port.ToString(System.Globalization.CultureInfo.InvariantCulture)]);
        }
        if (options.ApiKey != null)
        {
            args.AddRange(["--api-key-env", "GGEN_API_KEY"]);
            env["GGEN_API_KEY"] = options.ApiKey;
        }
        return await GGenServer.Start(resolved.Path, resolved.Backend, args, env, cancellationToken).ConfigureAwait(false);
    }

    private static List<string> LocalArgs(GGenOptions options, GGenBackend backend, Dictionary<string, string> env)
    {
        var args = new List<string>();
        foreach (var dir in options.ModelDirs)
        {
            args.AddRange(["--model-dir", dir]);
        }
        args.AddRange(["--backend", Backends.Name(backend)]);
        if (options.Device is { } device)
        {
            args.AddRange(["--device", device.ToString(System.Globalization.CultureInfo.InvariantCulture)]);
        }
        if (options.Engine != null)
        {
            args.AddRange(["--engine", options.Engine]);
        }
        if (!options.Download)
        {
            args.Add("--offline");
        }
        if (options.HfToken != null)
        {
            env["HF_TOKEN"] = options.HfToken;
        }
        return args;
    }

    /// <summary>Lists the devices of the backends this machine can run, as <c>ggen devices</c>.</summary>
    /// <param name="options">Takes <see cref="GGenOptions.BinaryDir"/>, <see cref="GGenOptions.Download"/> and <see cref="GGenOptions.DownloadProgress"/>.</param>
    /// <param name="cancellationToken">Stops the download and the listing.</param>
    public static async Task<IReadOnlyList<GGenDevice>> ListDevicesAsync(GGenOptions? options = null, CancellationToken cancellationToken = default) =>
        await Resolver.ListDevices((options ?? new GGenOptions()).Binary(), cancellationToken).ConfigureAwait(false);

    /// <summary>
    /// Writes the binaries of <see cref="GGenBundleOptions.Backends"/> for <see cref="GGenBundleOptions.Platform"/> to
    /// <see cref="GGenBundleOptions.BinaryDir"/> and the weights of <see cref="GGenBundleOptions.Models"/> to
    /// <see cref="GGenBundleOptions.ModelDirs"/>, with the CPU binary of this machine, Metal's on macOS arm64.
    /// </summary>
    /// <param name="options">What to bundle.</param>
    /// <param name="cancellationToken">Stops the bundling.</param>
    public static Task BundleAsync(GGenBundleOptions options, CancellationToken cancellationToken = default) =>
        BundleAsync(options, new BundleRunner(null, Backends.Relay(Os.Platform() ?? throw Binary.Unavailable("unsupported platform")), null, null), cancellationToken);

    internal static async Task BundleAsync(GGenBundleOptions options, BundleRunner runner, CancellationToken cancellationToken)
    {
        if ((options.BinaryDir == null) != (options.Backends.Count == 0))
        {
            var field = options.BinaryDir == null ? "binaryDir" : "backends";
            throw new GGenException(GGenErrorCode.InputInvalid, "binaryDir, backends: only together", field);
        }
        cancellationToken.ThrowIfCancellationRequested();
        if (options.BinaryDir != null)
        {
            var platform = options.Platform ?? Os.Platform() ?? throw Binary.Unavailable("unsupported platform");
            var binary = new BinaryOptions(runner.BinaryDir, true, null, runner.Releases);
            await Binary.PlaceBinaries(binary, runner.Backend, platform, options.Backends, options.BinaryDir, cancellationToken).ConfigureAwait(false);
        }
        if (options.Models.Count == 0)
        {
            return;
        }
        var open = new GGenOptions
        {
            BinaryDir = runner.BinaryDir,
            Backend = runner.Backend,
            Engine = runner.Engine,
            ModelDirs = options.ModelDirs.ToList(),
            HfToken = options.HfToken,
            Releases = runner.Releases,
        };
        var session = await OpenAsync(open, cancellationToken).ConfigureAwait(false);
        try
        {
            foreach (var model in options.Models)
            {
                var report = options.Progress;
                var progress = report == null ? null : new BundleReporter(p => report.Report(new GGenBundleProgress(model.Kind, p)));
                await session.FetchAsync(model, new GGenJobOptions { Progress = progress }, cancellationToken).ConfigureAwait(false);
            }
        }
        finally
        {
            await session.CloseAsync().ConfigureAwait(false);
        }
    }

    private sealed class BundleReporter(Action<GGenProgress> report) : IProgress<GGenProgress>
    {
        public void Report(GGenProgress value) => report(value);
    }

    /// <summary>Runs a job of <paramref name="request"/>. Cancelling the token cancels the job. Several may run at once.</summary>
    public Task<TResult> GenerateAsync<TResult>(GGenRequest<TResult> request, IProgress<GGenProgress>? progress = null, CancellationToken cancellationToken = default) =>
        GenerateAsync(request, new GGenJobOptions { Progress = progress }, cancellationToken);

    /// <summary>Runs a job of <paramref name="request"/>. Cancelling the token cancels the job. Several may run at once.</summary>
    public async Task<TResult> GenerateAsync<TResult>(GGenRequest<TResult> request, GGenJobOptions options, CancellationToken cancellationToken = default)
    {
        cancellationToken.ThrowIfCancellationRequested();
        var id = options.Id ?? Guid.NewGuid().ToString();
        byte[] line;
        try
        {
            line = Session.Line(w =>
            {
                w.WriteString("type", "submit");
                w.WriteString("id", id);
                w.WritePropertyName("request");
                request.Write(w);
            });
        }
        catch (Exception e) when (e is ArgumentException or NotSupportedException or InvalidOperationException)
        {
            throw new GGenException(GGenErrorCode.InputInvalid, $"the request: {e.Message}");
        }
        if (line.Length > Session.MaxLineBytes)
        {
            throw new GGenException(GGenErrorCode.PayloadTooLarge, $"the request exceeds {Session.MaxLineBytes} bytes");
        }
        var (serial, events) = _session.Submit(id, line);
        var ended = false;
        var progress = new GGenProgress("queued");
        try
        {
            while (true)
            {
                var message = await events.Take(cancellationToken).ConfigureAwait(false);
                var e = message.Event;
                ended = message.IsEnd;
                switch (message.Type)
                {
                    case "status":
                        progress = new GGenProgress(Json.String(e, "status"), Json.OptInt(e, "queuePosition"));
                        options.Progress?.Report(progress);
                        break;
                    case "progress" when Json.TryGet(e, "progress", out var stage):
                        progress = progress with
                        {
                            Stage = Json.String(stage, "stage"),
                            Completed = Json.Long(stage, "completed"),
                            Total = Json.Long(stage, "total"),
                        };
                        options.Progress?.Report(progress);
                        break;
                    case "log" when Json.TryGet(e, "record", out var record):
                        options.Log?.Report(Errors.ReadRecord(record));
                        break;
                    case "succeeded":
                        var outputs = new SortedDictionary<string, GGenOutput>(StringComparer.Ordinal);
                        foreach (var output in Json.List(e, "outputs", o => GGenOutput.Read(o, _moves)))
                        {
                            outputs[output.Name] = output;
                        }
                        var ran = Json.TryGet(e, "request", out var run) ? run : default;
                        return request.Decode(new GGenRawResult(outputs, ran));
                    case "cancelled":
                        throw new GGenException(GGenErrorCode.Cancelled, $"job {id} was cancelled");
                    case "failed" or "error":
                        throw message.Error!;
                }
            }
        }
        finally
        {
            if (!ended)
            {
                _session.Cancel(id, serial);
            }
        }
    }

    /// <summary>Downloads the default weights <paramref name="kind"/> loads without generating.</summary>
    public Task FetchAsync(string kind, IProgress<GGenProgress>? progress = null, CancellationToken cancellationToken = default) =>
        GenerateAsync(new GGenFetchRequest(kind), new GGenJobOptions { Progress = progress }, cancellationToken);

    /// <summary>Downloads the weights a kind loads, the defaults with any components in their place, without generating.</summary>
    public Task FetchAsync(GGenFetchRequest request, GGenJobOptions options, CancellationToken cancellationToken = default) =>
        GenerateAsync(request, options, cancellationToken);

    /// <summary>The backend, the device that runs jobs, the devices with their free memory, and the loaded model.</summary>
    public Task<GGenHealth> GetHealthAsync(CancellationToken cancellationToken = default) => _session.Health(cancellationToken);

    /// <summary>Cancels unfinished jobs, removes unsaved outputs and waits for the process to exit.</summary>
    public Task CloseAsync() => _session.Close();

    public async ValueTask DisposeAsync() => await CloseAsync().ConfigureAwait(false);

    /// <summary>Ends the process's input, so that it cancels its jobs and exits, without waiting.</summary>
    public void Dispose() => _session.End();
}

/// <summary>The state of the server.</summary>
public sealed record GGenHealth(string Status, string Version, GGenBackend Backend, int Device, IReadOnlyList<GGenHealthDevice> Devices, GGenLoadedSession? Loaded)
{
    internal static GGenHealth Read(JsonElement e) => new(
        Json.String(e, "status"),
        Json.String(e, "version"),
        Backends.Parse(Json.OptString(e, "backend")) ?? GGenBackend.Cpu,
        Json.Int(e, "device"),
        Json.List(e, "devices", d => new GGenHealthDevice(Json.Int(d, "index"), Json.String(d, "name"), Json.Long(d, "memoryFree"), Json.Long(d, "memoryTotal"))),
        Json.Object(e, "loaded", l => new GGenLoadedSession(Json.String(l, "family"), Json.OptString(l, "variant"), Json.String(l, "configId"))));
}

/// <summary>A device of the session's backend. Memory is in bytes.</summary>
public sealed record GGenHealthDevice(int Index, string Name, long MemoryFree, long MemoryTotal);

/// <summary>The model configuration a session holds. <c>Variant</c> is null for the family's default variant.</summary>
public sealed record GGenLoadedSession(string Family, string? Variant, string ConfigId);
