using System.Diagnostics;
using System.Runtime.InteropServices;

namespace GGen.Tests;

internal static class Support
{
    public static string Root { get; } = FindRoot();

    private static string FindRoot()
    {
        var dir = AppContext.BaseDirectory;
        while (!File.Exists(Path.Combine(dir, "openapi.json")))
        {
            dir = Path.GetDirectoryName(dir) ?? throw new InvalidOperationException("no openapi.json above the tests");
        }
        return dir;
    }

    public static bool IsWindows => OperatingSystem.IsWindows();

    public static string Media(string name) => Path.Combine(Root, "tests/conformance/media", name);

    public static string TestBinary =>
        Environment.GetEnvironmentVariable("GGEN_BIN") is { Length: > 0 } bin
            ? bin
            : Path.Combine(Root, "target/debug", IsWindows ? "ggen.exe" : "ggen");

    public static string Platform
    {
        get
        {
            var os = IsWindows ? "windows" : OperatingSystem.IsMacOS() ? "darwin" : "linux";
            var arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x86_64";
            return $"{os}-{arch}";
        }
    }

    public static string Executable(string binaryDir, string backend) =>
        Path.Combine(binaryDir, GGenVersion.Server, $"{Platform}-{backend}", "bin", IsWindows ? "ggen.exe" : "ggen");

    /// <summary>Writes an executable script from another process, so that a process a concurrent test starts does not hold it open for writing when it runs.</summary>
    public static void WriteScript(string path, string script)
    {
        var info = new ProcessStartInfo("sh") { RedirectStandardInput = true, UseShellExecute = false };
        info.ArgumentList.Add("-c");
        info.ArgumentList.Add("cat > \"$0\" && chmod 755 \"$0\"");
        info.ArgumentList.Add(path);
        using var cp = Process.Start(info)!;
        cp.StandardInput.Write(script);
        cp.StandardInput.Close();
        cp.WaitForExit();
        Assert.Equal(0, cp.ExitCode);
    }

    public static async Task<GGenException> Code(Task task, GGenErrorCode code)
    {
        var e = await Assert.ThrowsAsync<GGenException>(() => task);
        Assert.True(e.Code == code, $"want {code}, got {e.Code}: {e.Message}");
        return e;
    }
}

/// <summary>Temporary directories that live as long as the test that made them.</summary>
internal sealed class Dirs : IDisposable
{
    private readonly List<string> _dirs = [];

    public string NewDir()
    {
        var dir = Path.Combine(Path.GetTempPath(), "ggen-cs-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(dir);
        _dirs.Add(dir);
        return dir;
    }

    /// <summary>A binaryDir whose cpu backend, and metal on Apple silicon, link to the binary under test.</summary>
    public string BinaryDir()
    {
        var dir = NewDir();
        foreach (var backend in new[] { "cpu", "metal" })
        {
            if (backend == "metal" && Support.Platform != "darwin-arm64")
            {
                continue;
            }
            var exe = Support.Executable(dir, backend);
            Directory.CreateDirectory(Path.GetDirectoryName(exe)!);
            if (Support.IsWindows)
            {
                File.Copy(Support.TestBinary, exe);
            }
            else
            {
                File.CreateSymbolicLink(exe, Support.TestBinary);
            }
        }
        return dir;
    }

    /// <summary>The options of a session of the fake engine on the binary under test.</summary>
    public GGenOptions Fake() => new()
    {
        BinaryDir = BinaryDir(),
        ModelDirs = { NewDir() },
        Backend = GGenBackend.Cpu,
        Engine = "fake",
    };

    public void Dispose()
    {
        foreach (var dir in _dirs)
        {
            try
            {
                Directory.Delete(dir, recursive: true);
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException)
            {
            }
        }
    }
}

/// <summary>Reports synchronously, on the thread of the job.</summary>
internal sealed class Reporter<T>(Action<T> report) : IProgress<T>
{
    public void Report(T value) => report(value);
}
