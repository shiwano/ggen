using System.Diagnostics;

namespace GGen.Tests;

public sealed class ProcessesTests
{
    [Fact]
    public async Task ShellQuotedArgumentsReachAShellUnchanged()
    {
        if (OperatingSystem.IsWindows())
        {
            return;
        }
        string[] args = ["", "plain", "it's", "a\\b", "with space", "\"quoted\"", "''", "\\'", "$HOME `x`"];
        var info = new ProcessStartInfo("/bin/sh")
        {
            RedirectStandardOutput = true,
            UseShellExecute = false,
        };
        info.ArgumentList.Add("-c");
        info.ArgumentList.Add("printf '%s\\0' " + string.Join(" ", args.Select(Processes.ShellQuote)));
        using var process = Process.Start(info)!;
        var output = await process.StandardOutput.ReadToEndAsync(TestContext.Current.CancellationToken);
        await process.WaitForExitAsync(TestContext.Current.CancellationToken);
        Assert.Equal(args, output.Split('\0')[..^1]);
    }
}
