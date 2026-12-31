using System.ComponentModel;
using System.Diagnostics;
#if !NETCOREAPP2_1_OR_GREATER
using System.Runtime.InteropServices;
#endif
using System.Text;

namespace GGen;

internal static class Processes
{
    private static void AddArguments(ProcessStartInfo info, IEnumerable<string> args)
    {
#if NETCOREAPP2_1_OR_GREATER
        foreach (var arg in args)
        {
            info.ArgumentList.Add(arg);
        }
#else
        info.Arguments = string.Join(" ", args.Select<string, string>(SplitsLikeShell ? ShellQuote : WindowsQuote));
#endif
    }

    internal static string ShellQuote(string arg) => "'" + arg.Replace("'", "'\\''") + "'";

#if !NETCOREAPP2_1_OR_GREATER
    private static readonly bool SplitsLikeShell =
        Type.GetType("Mono.Runtime") != null && !RuntimeInformation.IsOSPlatform(OSPlatform.Windows);

    private static string WindowsQuote(string arg)
    {
        if (arg.Length > 0 && arg.IndexOfAny([' ', '\t', '\n', '\v', '"']) < 0)
        {
            return arg;
        }
        var quoted = new StringBuilder("\"");
        var backslashes = 0;
        foreach (var c in arg)
        {
            if (c == '\\')
            {
                backslashes++;
                continue;
            }
            quoted.Append('\\', c == '"' ? (backslashes * 2) + 1 : backslashes);
            quoted.Append(c);
            backslashes = 0;
        }
        quoted.Append('\\', backslashes * 2);
        return quoted.Append('"').ToString();
    }
#endif

    private const int Etxtbsy = 26;

    /// <summary>
    /// Starts <paramref name="binary"/> without the caller's <c>GGEN_API_KEY</c>, with <paramref name="env"/> on top of
    /// its environment. A failure is <see cref="GGenErrorCode.ProcessExited"/> of <paramref name="command"/>.
    /// </summary>
    public static async Task<Child> Start(string command, string binary, IEnumerable<string> args, IDictionary<string, string>? env, CancellationToken ct)
    {
        var info = new ProcessStartInfo(binary)
        {
            UseShellExecute = false,
            RedirectStandardInput = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            StandardOutputEncoding = Utf8,
            CreateNoWindow = true,
        };
        AddArguments(info, args);
        info.Environment.Remove("GGEN_API_KEY");
        foreach (var (name, value) in env ?? new Dictionary<string, string>())
        {
            info.Environment[name] = value;
        }
        try
        {
            return new Child(await Start(info, ct).ConfigureAwait(false));
        }
        catch (Exception e) when (e is not OperationCanceledException)
        {
            throw new GGenException(GGenErrorCode.ProcessExited, $"{command}: {e.Message}");
        }
    }

    /// <summary>Starts <paramref name="info"/>, retrying while the executable is still open for writing in a process forked before it was closed.</summary>
    private static async Task<Process> Start(ProcessStartInfo info, CancellationToken ct)
    {
        for (var attempt = 1; ; attempt++)
        {
            try
            {
                return Process.Start(info) ?? throw new IOException("no process");
            }
            catch (Win32Exception e) when (e.NativeErrorCode == Etxtbsy && attempt < 10)
            {
                await Task.Delay(TimeSpan.FromMilliseconds(20 * attempt), ct).ConfigureAwait(false);
            }
        }
    }

    private static readonly UTF8Encoding Utf8 = new(encoderShouldEmitUTF8Identifier: false);
}

internal static class Tasks
{
    /// <summary>Returns once <paramref name="task"/> ended, however it did, or <paramref name="ct"/> is cancelled, without throwing.</summary>
    public static async Task EndOrCancel(this Task task, CancellationToken ct)
    {
        var cancelled = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
        using (ct.Register(() => cancelled.TrySetResult(true)))
        {
            await Task.WhenAny(task, cancelled.Task).ConfigureAwait(false);
        }
    }
}

/// <summary>A process and the end of its stderr.</summary>
internal sealed class Child : IDisposable
{
    private readonly Process _process;
    private readonly StderrTail _tail = new();
    private readonly Task _stderr;

    public Child(Process process)
    {
        _process = process;
        Id = process.Id;
        Stdin = process.StandardInput.BaseStream;
        Stdout = process.StandardOutput;
        _stderr = _tail.Read(process.StandardError.BaseStream);
    }

    public int Id { get; }

    public Stream Stdin { get; }

    public StreamReader Stdout { get; }

    public string Stderr => _tail.Text();

    public void CloseStdin()
    {
        try
        {
            Stdin.Dispose();
        }
        catch (Exception e) when (e is IOException or ObjectDisposedException)
        {
        }
    }

    public void Kill()
    {
        try
        {
            _process.Kill();
        }
        catch (Exception e) when (e is InvalidOperationException or Win32Exception or NotSupportedException)
        {
        }
    }

    /// <summary>Waits for the end of stderr and the exit, and gives the exit code.</summary>
    public async Task<int> Exit()
    {
        await _stderr.ConfigureAwait(false);
#if NET5_0_OR_GREATER
        await _process.WaitForExitAsync().ConfigureAwait(false);
#else
        await Task.Run(_process.WaitForExit).ConfigureAwait(false);
#endif
        var code = _process.ExitCode;
        _process.Dispose();
        return code;
    }

    public void Dispose() => _process.Dispose();
}

/// <summary>The last bytes a process wrote to stderr.</summary>
internal sealed class StderrTail
{
    private const int Size = 16 * 1024;
    private readonly List<byte> _tail = [];

    public async Task Read(Stream stderr)
    {
        using var input = stderr;
        var buffer = new byte[8192];
        try
        {
            int n;
            while ((n = await stderr.ReadAsync(buffer, 0, buffer.Length).ConfigureAwait(false)) > 0)
            {
                lock (_tail)
                {
                    _tail.AddRange(buffer.Take(n));
                    if (_tail.Count > Size)
                    {
                        _tail.RemoveRange(0, _tail.Count - Size);
                    }
                }
            }
        }
        catch (Exception e) when (e is IOException or ObjectDisposedException)
        {
        }
    }

    public string Text()
    {
        lock (_tail)
        {
            return Encoding.UTF8.GetString([.. _tail]);
        }
    }
}
