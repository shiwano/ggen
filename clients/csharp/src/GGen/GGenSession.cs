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
        var args = new List<string>();
        var env = new Dictionary<string, string>();
        if (options.Url != null)
        {
            args.AddRange(["--url", options.Url]);
            if (options.ApiKey != null)
            {
                args.AddRange(["--api-key-env", "GGEN_API_KEY"]);
                env["GGEN_API_KEY"] = options.ApiKey;
            }
        }
        else
        {
            foreach (var dir in options.ModelDirs)
            {
                args.AddRange(["--model-dir", dir]);
            }
            args.AddRange(["--backend", Backends.Name(resolved.Backend)]);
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
        }
        var session = await Session.Start(resolved.Path, args, env, cancellationToken).ConfigureAwait(false);
        return new GGenSession(session);
    }

    /// <summary>Lists the devices of the backends this machine can run, as <c>ggen devices</c>.</summary>
    /// <param name="options">Takes <see cref="GGenOptions.BinaryDir"/>, <see cref="GGenOptions.Download"/> and <see cref="GGenOptions.DownloadProgress"/>.</param>
    /// <param name="cancellationToken">Stops the download and the listing.</param>
    public static async Task<IReadOnlyList<GGenDevice>> ListDevicesAsync(GGenOptions? options = null, CancellationToken cancellationToken = default) =>
        await Resolver.ListDevices((options ?? new GGenOptions()).Binary(), cancellationToken).ConfigureAwait(false);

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

    /// <summary>Downloads the default weights of <paramref name="family"/> without generating.</summary>
    public Task FetchAsync(string family, IProgress<GGenProgress>? progress = null, CancellationToken cancellationToken = default) =>
        GenerateAsync(new GGenFetchRequest(family), new GGenJobOptions { Progress = progress }, cancellationToken);

    /// <summary>Downloads the default weights of a family, with any components in their place, without generating.</summary>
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
