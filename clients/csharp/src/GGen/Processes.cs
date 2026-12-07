using System.ComponentModel;
using System.Diagnostics;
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
        info.Arguments = string.Join(" ", args.Select(Quote));
#endif
    }

#if !NETCOREAPP2_1_OR_GREATER
    private static string Quote(string arg)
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
