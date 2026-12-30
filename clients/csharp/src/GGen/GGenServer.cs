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
    private readonly Child _child;
    private volatile bool _closing;

    private GGenServer(Child child, GGenBackend backend, string host, int port, Task<int> exit, Func<int, GGenException> failure)
    {
        _child = child;
        ProcessId = child.Id;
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
        var child = await Processes.Start(binary, binary, ["serve", .. args, "--exit-on-stdin-eof"], env, ct).ConfigureAwait(false);
        var first = child.Stdout.ReadLineAsync();
        var exit = Exit(child, first);
        GGenException Failure(int code) => new(GGenErrorCode.ProcessExited, $"{binary} exited ({code})", stderr: child.Stderr);

        string? line;
        using (ct.Register(child.Kill))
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
            child.Kill();
            throw new GGenException(GGenErrorCode.ProcessExited, $"{binary}: unexpected output: {line}");
        }
        return new GGenServer(child, backend, host, port, exit, Failure);
    }

    /// <summary>Drains the output and returns the exit status.</summary>
    private static async Task<int> Exit(Child child, Task<string?> first)
    {
        try
        {
            if (await first.ConfigureAwait(false) != null)
            {
                while (await child.Stdout.ReadLineAsync().ConfigureAwait(false) != null)
                {
                }
            }
        }
        catch (Exception e) when (e is IOException or ObjectDisposedException)
        {
        }
        return await child.Exit().ConfigureAwait(false);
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
        _child.CloseStdin();
    }
}
