using System.Diagnostics;
using System.Globalization;
using System.Net;
using System.Net.Sockets;
using System.Text.Json;

namespace GGen;

/// <summary>
/// A <c>ggen serve</c> process. It lives until <see cref="CloseAsync"/> or <see cref="DisposeAsync"/>;
/// <see cref="Dispose"/> ends it without waiting.
/// </summary>
public sealed class GGenServer : IAsyncDisposable, IDisposable
{
    private readonly StreamWriter _stdin;
    private volatile bool _closing;

    private GGenServer(StreamWriter stdin, int processId, GGenBackend backend, string host, int port, Task<int> exit, Func<int, GGenException> failure)
    {
        _stdin = stdin;
        ProcessId = processId;
        Backend = backend;
        Host = host;
        Port = port;
        Url = $"http://{UrlHost(host)}:{port.ToString(CultureInfo.InvariantCulture)}";
        Exited = Watch(exit, failure);
        _ = Exited.ContinueWith(t => t.Exception, TaskScheduler.Default);
    }

    /// <summary>The backend the server runs.</summary>
    public GGenBackend Backend { get; }

    /// <summary>The address it listens on.</summary>
    public string Host { get; }

    public int Port { get; }

    /// <summary>The URL to pass as <see cref="GGenOptions.Url"/>: the loopback address when it listens on every address.</summary>
    public string Url { get; }

    /// <summary>The process ID of <c>ggen serve</c>.</summary>
    public int ProcessId { get; }

    /// <summary>
    /// Completes when the process exits: successfully after <see cref="CloseAsync"/>, <see cref="Dispose"/> or exit status 0,
    /// otherwise with <see cref="GGenErrorCode.ProcessExited"/>.
    /// </summary>
    public Task Exited { get; }

    internal static async Task<GGenServer> Start(string binary, GGenBackend backend, IEnumerable<string> args, IDictionary<string, string> env, CancellationToken ct)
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
        Processes.AddArguments(info, ["serve", .. args, "--exit-on-stdin-eof"]);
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
        var stdin = process.StandardInput;
        var processId = process.Id;
        var tail = new StderrTail();
        var stderr = tail.Read(process.StandardError.BaseStream);
        var first = process.StandardOutput.ReadLineAsync();
        var exit = Exit(process, first, stderr);
        GGenException Failure(int code) => new(GGenErrorCode.ProcessExited, $"{binary} exited ({code})", stderr: tail.Text());

        string? line;
        using (ct.Register(() => Processes.Kill(process)))
        {
            await Task.WhenAny(first, Task.Delay(Timeout.Infinite, ct)).ConfigureAwait(false);
            ct.ThrowIfCancellationRequested();
            try
            {
                line = await first.ConfigureAwait(false);
            }
            catch (Exception e) when (e is IOException or ObjectDisposedException)
            {
                line = null;
            }
        }
        if (line == null)
        {
            throw Failure(await exit.ConfigureAwait(false));
        }
        if (!Listening(line, out var host, out var port))
        {
            Processes.Kill(process);
            throw new GGenException(GGenErrorCode.ProcessExited, $"{binary}: unexpected output: {line}");
        }
        return new GGenServer(stdin, processId, backend, host, port, exit, Failure);
    }

    /// <summary>Drains the output and returns the exit status.</summary>
    private static async Task<int> Exit(Process process, Task<string?> first, Task stderr)
    {
        var stdout = process.StandardOutput;
        try
        {
            if (await first.ConfigureAwait(false) != null)
            {
                while (await stdout.ReadLineAsync().ConfigureAwait(false) != null)
                {
                }
            }
        }
        catch (Exception e) when (e is IOException or ObjectDisposedException)
        {
        }
        await stderr.ConfigureAwait(false);
        await Processes.WaitForExit(process).ConfigureAwait(false);
        var code = process.ExitCode;
        process.Dispose();
        return code;
    }

    private async Task Watch(Task<int> exit, Func<int, GGenException> failure)
    {
        var code = await exit.ConfigureAwait(false);
        if (code != 0 && !_closing)
        {
            throw failure(code);
        }
    }

    private static bool Listening(string line, out string host, out int port)
    {
        host = "";
        port = 0;
        try
        {
            using var doc = JsonDocument.Parse(line);
            var e = doc.RootElement;
            if (e.ValueKind != JsonValueKind.Object
                || !e.TryGetProperty("event", out var name) || name.ValueKind != JsonValueKind.String || name.GetString() != "listening"
                || !e.TryGetProperty("host", out var h) || h.ValueKind != JsonValueKind.String
                || !e.TryGetProperty("port", out var p) || p.ValueKind != JsonValueKind.Number || !p.TryGetInt32(out port))
            {
                return false;
            }
            host = h.GetString()!;
            return true;
        }
        catch (JsonException)
        {
            return false;
        }
    }

    private static string UrlHost(string host) => host switch
    {
        "0.0.0.0" => "127.0.0.1",
        "::" => "[::1]",
        _ when IPAddress.TryParse(host, out var ip) && ip.AddressFamily == AddressFamily.InterNetworkV6 => $"[{host}]",
        _ => host,
    };

    /// <summary>Cancels unfinished jobs and waits for the process to exit, however it exits.</summary>
    public async Task CloseAsync()
    {
        Dispose();
        await Task.WhenAny(Exited).ConfigureAwait(false);
    }

    public async ValueTask DisposeAsync() => await CloseAsync().ConfigureAwait(false);

    /// <summary>Ends the process's input, so that it cancels its jobs and exits, without waiting.</summary>
    public void Dispose()
    {
        _closing = true;
        try
        {
            _stdin.Dispose();
        }
        catch (Exception e) when (e is IOException or ObjectDisposedException)
        {
        }
    }
}
