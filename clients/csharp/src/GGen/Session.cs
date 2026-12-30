using System.Collections.Concurrent;
using System.Diagnostics;
using System.Text.Json;

namespace GGen;

/// <summary>What a job hears from the session: updates, then one end.</summary>
internal sealed record JobEvent(string Type, JsonElement Event, GGenException? Error = null)
{
    public bool IsEnd => Type is "succeeded" or "failed" or "cancelled" or "error";
}

/// <summary>An unbounded queue that one reader awaits.</summary>
internal sealed class AsyncQueue<T>
{
    private readonly ConcurrentQueue<T> _items = new();
    private readonly SemaphoreSlim _count = new(0);

    public void Add(T item)
    {
        _items.Enqueue(item);
        _count.Release();
    }

    public async Task<T> Take(CancellationToken ct)
    {
        await _count.WaitAsync(ct).ConfigureAwait(false);
        _items.TryDequeue(out var item);
        return item!;
    }
}

/// <summary>One <c>ggen session</c> process and the JSON lines exchanged with it.</summary>
internal sealed class Session
{
    /// <summary>The default <c>--max-job-bytes</c> of <c>ggen session</c>.</summary>
    public const int MaxLineBytes = 16 << 20;
    /// <summary>The deepest nesting of a line that <c>ggen session</c> parses.</summary>
    public const int MaxDepth = 127;

    private readonly Process _process;
    private readonly string _binary;
    private readonly object _gate = new();
    private readonly Dictionary<string, (long Serial, AsyncQueue<JobEvent> Events)> _pending = [];
    private readonly Dictionary<string, TaskCompletionSource<GGenHealth>> _queries = [];
    private readonly AsyncQueue<byte[]?> _out = new();
    private readonly TaskCompletionSource<GGenBackend> _ready = new(TaskCreationOptions.RunContinuationsAsynchronously);
    private readonly TaskCompletionSource<bool> _done = new(TaskCreationOptions.RunContinuationsAsynchronously);
    private readonly StderrTail _tail = new();
    private bool _closing;
    private GGenException? _exit;
    private long _serial;

    private readonly IProgress<GGenProvision>? _provision;

    private Session(Process process, string binary, IProgress<GGenProvision>? provision)
    {
        _process = process;
        _binary = binary;
        _provision = provision;
        ProcessId = process.Id;
    }

    public GGenBackend Backend { get; private set; }

    public int ProcessId { get; }

    public bool HasExited => _done.Task.IsCompleted;

    /// <summary>Starts a session; with <paramref name="endOnCancel"/>, a cancelled start ends the input and waits for the exit instead of killing the process.</summary>
    public static async Task<Session> Start(string binary, IEnumerable<string> args, IDictionary<string, string> env, IProgress<GGenProvision>? provision, bool endOnCancel, CancellationToken ct)
    {
        var info = new ProcessStartInfo(binary)
        {
            UseShellExecute = false,
            RedirectStandardInput = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            StandardOutputEncoding = Processes.Utf8,
            CreateNoWindow = true,
        };
        Processes.AddArguments(info, ["session", .. args]);
        info.Environment.Remove("GGEN_API_KEY");
        foreach (var (name, value) in env)
        {
            info.Environment[name] = value;
        }
        Process process;
        try
        {
            process = await Processes.Start(info, ct).ConfigureAwait(false);
        }
        catch (Exception e) when (e is not OperationCanceledException)
        {
            throw new GGenException(GGenErrorCode.ProcessExited, $"{binary}: {e.Message}");
        }
        var session = new Session(process, binary, provision);
        _ = session.Write(process.StandardInput.BaseStream);
        _ = session.Read(process.StandardOutput, session._tail.Read(process.StandardError.BaseStream));

        try
        {
            using (ct.Register(() =>
            {
                if (!endOnCancel)
                {
                    Processes.Kill(process);
                }
            }))
            {
                await Task.WhenAny(session._ready.Task, Task.Delay(Timeout.Infinite, ct)).ConfigureAwait(false);
            }
            if (ct.IsCancellationRequested)
            {
                if (endOnCancel)
                {
                    await session.Close().ConfigureAwait(false);
                }
                else
                {
                    Processes.Kill(process);
                    session.End();
                }
                throw new OperationCanceledException(ct);
            }
            session.Backend = await session._ready.Task.ConfigureAwait(false);
            return session;
        }
        catch (Exception e) when (e is not OperationCanceledException)
        {
            await session.Close().ConfigureAwait(false);
            throw;
        }
    }

    private GGenException? CheckOpen()
    {
        if (_exit != null)
        {
            return _exit;
        }
        return _closing ? new GGenException(GGenErrorCode.ProcessExited, "the session is closed") : null;
    }

    public (long Serial, AsyncQueue<JobEvent> Events) Submit(string id, byte[] line)
    {
        var events = new AsyncQueue<JobEvent>();
        lock (_gate)
        {
            if (CheckOpen() is { } closed)
            {
                throw closed;
            }
            if (_pending.ContainsKey(id))
            {
                throw new GGenException(GGenErrorCode.JobConflict, $"job {id} is already running");
            }
            var serial = ++_serial;
            _pending[id] = (serial, events);
            _out.Add(line);
            return (serial, events);
        }
    }

    /// <summary>Asks the process to cancel the job of <paramref name="serial"/>, unless it ended; a later job of the same ID is left alone.</summary>
    public void Cancel(string id, long serial)
    {
        lock (_gate)
        {
            if (_pending.TryGetValue(id, out var pending) && pending.Serial == serial)
            {
                _out.Add(Line(w =>
                {
                    w.WriteString("type", "cancel");
                    w.WriteString("id", id);
                }));
            }
        }
    }

    public async Task<GGenHealth> Health(CancellationToken ct)
    {
        var id = Guid.NewGuid().ToString();
        var answer = new TaskCompletionSource<GGenHealth>(TaskCreationOptions.RunContinuationsAsynchronously);
        lock (_gate)
        {
            if (CheckOpen() is { } closed)
            {
                throw closed;
            }
            _queries[id] = answer;
            _out.Add(Line(w =>
            {
                w.WriteString("type", "health");
                w.WriteString("id", id);
            }));
        }
        try
        {
            using (ct.Register(() => answer.TrySetCanceled(ct)))
            {
                return await answer.Task.ConfigureAwait(false);
            }
        }
        finally
        {
            lock (_gate)
            {
                _queries.Remove(id);
            }
        }
    }

    /// <summary>Ends the input, so the process cancels its jobs and exits, and waits for it.</summary>
    public Task Close()
    {
        End();
        return _done.Task;
    }

    /// <summary>Ends the input without waiting.</summary>
    public void End()
    {
        lock (_gate)
        {
            _closing = true;
        }
        _out.Add(null);
    }

    public static byte[] Line(Action<Utf8JsonWriter> fields)
    {
        using var buffer = new MemoryStream();
        using (var w = new Utf8JsonWriter(buffer, new JsonWriterOptions { Encoder = System.Text.Encodings.Web.JavaScriptEncoder.UnsafeRelaxedJsonEscaping, MaxDepth = MaxDepth }))
        {
            w.WriteStartObject();
            fields(w);
            w.WriteEndObject();
        }
        buffer.WriteByte((byte)'\n');
        return buffer.ToArray();
    }

    private void Receive(string type, JsonElement e)
    {
        if (Json.OptString(e, "id") is not { } id)
        {
            return;
        }
        lock (_gate)
        {
            if (type is "health" or "error" && _queries.TryGetValue(id, out var query))
            {
                _queries.Remove(id);
                if (type == "health" && Json.TryGet(e, "health", out var health))
                {
                    query.TrySetResult(GGenHealth.Read(health));
                }
                else
                {
                    query.TrySetException(Errors.Read(e));
                }
                return;
            }
            if (!_pending.TryGetValue(id, out var pending))
            {
                return;
            }
            if (type == "status" && Json.OptString(e, "status") == null)
            {
                throw new InvalidOperationException("status without status");
            }
            if (type == "succeeded" && Json.TryGet(e, "outputs", out var outputs) && outputs.ValueKind != JsonValueKind.Array)
            {
                throw new InvalidOperationException("outputs is not an array");
            }
            JobEvent message;
            switch (type)
            {
                case "status" or "log" or "succeeded" or "cancelled":
                    message = new JobEvent(type, e);
                    break;
                case "failed":
                    message = new JobEvent(type, e, Errors.Read(e).WithLog(Json.List(e, "log", GGenLogRecord.Read)));
                    break;
                case "error":
                    message = new JobEvent(type, e, Errors.Read(e));
                    break;
                default:
                    return;
            }
            pending.Events.Add(message);
            if (message.IsEnd)
            {
                _pending.Remove(id);
            }
        }
    }

    /// <summary>Fails what waits for an event that cannot be read; a job that has not ended is cancelled.</summary>
    private void Refuse(JsonElement e, GGenException failure)
    {
        string id;
        string type;
        try
        {
            id = Json.String(e, "id");
            type = Json.String(e, "type");
        }
        catch (InvalidOperationException)
        {
            return;
        }
        lock (_gate)
        {
            if (_queries.TryGetValue(id, out var query))
            {
                _queries.Remove(id);
                query.TrySetException(failure);
                return;
            }
            if (!_pending.TryGetValue(id, out var pending))
            {
                return;
            }
            pending.Events.Add(new JobEvent("error", default, failure));
            if (type is "succeeded" or "failed" or "cancelled" or "error")
            {
                _pending.Remove(id);
            }
            else
            {
                Cancel(id, pending.Serial);
            }
        }
    }

    private async Task Write(Stream stdin)
    {
        try
        {
            while (await _out.Take(CancellationToken.None).ConfigureAwait(false) is { } line)
            {
                await stdin.WriteAsync(line, 0, line.Length).ConfigureAwait(false);
                await stdin.FlushAsync().ConfigureAwait(false);
            }
        }
        catch (Exception e) when (e is IOException or ObjectDisposedException)
        {
        }
        finally
        {
            try
            {
                stdin.Dispose();
            }
            catch (Exception e) when (e is IOException or ObjectDisposedException)
            {
            }
        }
    }

    private string Tail() => _tail.Text();

    /// <summary>Reports a provision event; an exception of the report fails the start and ends the input.</summary>
    private void Provision(JsonElement e)
    {
        if (_provision == null || _ready.Task.IsCompleted)
        {
            return;
        }
        try
        {
            _provision.Report(new GGenProvision(Json.String(e, "name"), Json.String(e, "status"), Json.Long(e, "elapsedMs")));
        }
        catch (Exception error)
        {
            _ready.TrySetException(error);
            End();
        }
    }

    private async Task Read(StreamReader stdout, Task stderr)
    {
        var ready = false;
        try
        {
            while (await stdout.ReadLineAsync().ConfigureAwait(false) is { } line)
            {
                JsonElement e;
                try
                {
                    using var doc = JsonDocument.Parse(line);
                    e = doc.RootElement.Clone();
                }
                catch (JsonException)
                {
                    continue;
                }
                string type;
                try
                {
                    type = Json.String(e, "type");
                    if (ready)
                    {
                        Receive(type, e);
                    }
                }
                catch (InvalidOperationException error)
                {
                    var unreadable = new GGenException(GGenErrorCode.Internal, $"an unreadable event: {error.Message}");
                    if (ready)
                    {
                        Refuse(e, unreadable);
                    }
                    else
                    {
                        _ready.TrySetException(unreadable);
                    }
                    continue;
                }
                if (ready)
                {
                    continue;
                }
                if (type == "ready")
                {
                    ready = true;
                    var backend = Json.TryGet(e, "health", out var health) ? GGenHealth.Read(health).Backend : GGenBackend.Cpu;
                    _ready.TrySetResult(backend);
                }
                else if (type == "provision")
                {
                    Provision(e);
                }
                else if (type == "error")
                {
                    _ready.TrySetException(Errors.Read(e).WithStderr(Tail()));
                }
            }
        }
        catch (Exception e) when (e is IOException or ObjectDisposedException)
        {
        }
        stdout.Dispose();
        await stderr.ConfigureAwait(false);
        await Processes.WaitForExit(_process).ConfigureAwait(false);
        var failure = new GGenException(GGenErrorCode.ProcessExited, $"{_binary} exited ({_process.ExitCode})", stderr: Tail());
        _process.Dispose();
        List<AsyncQueue<JobEvent>> pending;
        List<TaskCompletionSource<GGenHealth>> queries;
        bool closing;
        lock (_gate)
        {
            _exit = failure;
            pending = [.. _pending.Values.Select(p => p.Events)];
            queries = [.. _queries.Values];
            _pending.Clear();
            _queries.Clear();
            closing = _closing;
        }
        _ready.TrySetException(failure);
        _out.Add(null);
        foreach (var job in pending)
        {
            var end = closing ? new GGenException(GGenErrorCode.Cancelled, "the session was closed") : failure;
            job.Add(new JobEvent("failed", default, end));
        }
        foreach (var query in queries)
        {
            query.TrySetException(failure);
        }
        _done.TrySetResult(true);
    }
}

internal static class Errors
{
    public static GGenException Read(JsonElement e) =>
        Json.TryGet(e, "error", out var error)
            ? new GGenException(ErrorCodes.Parse(Json.String(error, "code")), Json.String(error, "message"), Json.OptString(error, "field"))
            : new GGenException(GGenErrorCode.Internal, "an error event without an error");
}
