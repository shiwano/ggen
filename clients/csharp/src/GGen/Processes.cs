using System.ComponentModel;
using System.Diagnostics;
#if !NETCOREAPP2_1_OR_GREATER
using System.Runtime.InteropServices;
#endif
using System.Text;

namespace GGen;

internal static class Processes
{
    public static void AddArguments(ProcessStartInfo info, IEnumerable<string> args)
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

    /// <summary>Starts <paramref name="info"/>, retrying while the executable is still open for writing in a process forked before it was closed.</summary>
    public static async Task<Process> Start(ProcessStartInfo info, CancellationToken ct)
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

    public static void Kill(Process process)
    {
        try
        {
            process.Kill();
        }
        catch (Exception e) when (e is InvalidOperationException or Win32Exception or NotSupportedException)
        {
        }
    }

    public static Task WaitForExit(Process process)
    {
#if NET5_0_OR_GREATER
        return process.WaitForExitAsync();
#else
        return Task.Run(process.WaitForExit);
#endif
    }

    public static async Task<byte[]> ReadAll(Stream stream)
    {
        using var input = stream;
        using var buffer = new MemoryStream();
        await stream.CopyToAsync(buffer).ConfigureAwait(false);
        return buffer.ToArray();
    }

    public static readonly UTF8Encoding Utf8 = new(encoderShouldEmitUTF8Identifier: false);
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
