using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Text.RegularExpressions;

namespace GGen.Tests;

public class ResolverTests
{
    [Fact]
    public async Task AProbeWithASpaceInItsPathRunsWithoutArguments()
    {
        Assert.SkipWhen(Support.IsWindows, "the probe is a shell script");
        using var dirs = new Dirs();
        var dir = Path.Combine(dirs.NewDir(), "with space");
        Directory.CreateDirectory(dir);
        var probe = Path.Combine(dir, "a probe");
        Support.WriteScript(probe, "#!/bin/sh\n[ $# -eq 0 ] || exit 2\necho '{\"devices\":[{\"backend\":\"cpu\",\"index\":0,\"name\":\"cpu\",\"memoryTotal\":1}]}'\n");
        var listed = await Binary.ProbeDevices(probe, TestContext.Current.CancellationToken);
        Assert.Equal(GGenBackend.Cpu, Assert.Single(listed).Backend);
    }

    [Fact]
    public void ASavedManifestThatIsNotUtf8IsUnreadable()
    {
        using var dirs = new Dirs();
        var dir = dirs.NewDir();
        var text = new List<byte>(Encoding.UTF8.GetBytes($"{{\"version\":\"{GGenVersion.Server}\",\"archives\":{{\"x\":{{\"url\":\"http://a/"));
        text.Add(0xff);
        text.AddRange(Encoding.UTF8.GetBytes($"\",\"sha256\":\"{new string('0', 64)}\",\"size\":1}}}}}}"));
        File.WriteAllBytes(Path.Combine(dir, "manifest.json"), [.. text]);
        Assert.Null(Binary.SavedManifest(dir, GGenVersion.Server));
    }

    [Fact]
    public void ThePackageRunsTheServerOfThisTreeAndSharesItsMajorAndMinor()
    {
        var cargo = File.ReadAllText(Path.Combine(Support.Root, "Cargo.toml"));
        var server = Regex.Match(cargo, "(?ms)^\\[package\\][^\\[]*?^version = \"([^\"]+)\"").Groups[1].Value;
        Assert.Equal(GGenVersion.Server, server);
        var client = GGenVersion.Package.Split('.').Select(int.Parse).ToArray();
        var pinned = GGenVersion.Server.Split('.').Select(int.Parse).ToArray();
        Assert.True(
            client[0] == pinned[0] && client[1] == pinned[1] && client[2] >= pinned[2],
            $"the package {GGenVersion.Package} must keep the major and minor of GGenVersion.Server {GGenVersion.Server} and a patch not below it");
    }

    [Fact]
    public async Task CancellingStopsTheDownload()
    {
        using var listener = new TcpListener(IPAddress.Loopback, 0);
        listener.Start();
        var held = new List<TcpClient>();
        _ = Task.Run(async () =>
        {
            while (true)
            {
                try
                {
                    held.Add(await listener.AcceptTcpClientAsync(TestContext.Current.CancellationToken));
                }
                catch (Exception e) when (e is ObjectDisposedException or SocketException)
                {
                    return;
                }
            }
        }, TestContext.Current.CancellationToken);
        using var dirs = new Dirs();
        var options = new BinaryOptions(dirs.NewDir(), true, true, null, $"http://127.0.0.1:{((IPEndPoint)listener.LocalEndpoint).Port}");
        using var timeout = new CancellationTokenSource(TimeSpan.FromMilliseconds(500));
        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => Resolver.Resolve(options, GGenBackend.Cpu, timeout.Token));
    }

    /// <summary>
    /// Downloads the CPU binary of GGenVersion.Server into <c>$GGEN_RESOLVE_DIR</c> and appends
    /// <c>GGEN_BIN=&lt;its path&gt;</c> to <c>$GGEN_RESOLVE_ENV</c>, for testing a release against it.
    /// </summary>
    [Fact]
    public async Task ResolveTheReleasedBinary()
    {
        if (Environment.GetEnvironmentVariable("GGEN_RESOLVE_DIR") is not { Length: > 0 } dir)
        {
            return;
        }
        var resolved = await Resolver.Resolve(new BinaryOptions(dir, true, true, null, null), GGenBackend.Cpu, TestContext.Current.CancellationToken);
        File.AppendAllText(Environment.GetEnvironmentVariable("GGEN_RESOLVE_ENV")!, $"GGEN_BIN={resolved.Path}\n");
    }
}
