using System.Diagnostics;
using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace GGen.Tests;

public class GGenTests
{
    private static CancellationToken Token => TestContext.Current.CancellationToken;

    private static Krea2ImageGenerate Image(long seed) => new()
    {
        Inputs = new() { Prompt = "A white ceramic teapot.", Width = 256, Height = 256, Seed = seed },
    };

    private static StableAudioAudioGenerate Rain() => new()
    {
        Inputs = new() { Prompt = "Rain.", Steps = 1000 },
    };

    private static Qwen3TtsAudioSpeech Speech() => new()
    {
        Inputs = new() { Prompt = "Hello.", References = [new(Support.Media("voice.wav"))] },
    };

    [Fact]
    public async Task OutputsCanBeReadStreamedAndSavedAndUnsavedOnesGoAtClose()
    {
        using var dirs = new Dirs();
        var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var output = dirs.NewDir();
        var first = await ggen.RunAsync(Image(1), new GGenJobOptions { Id = "kept" }, Token);
        var second = await ggen.RunAsync(Image(2), cancellationToken: Token);
        var data = await first.Image.ReadAllBytesAsync(Token);
        Assert.Equal(first.Image.Size, data.Length);
        using (var stream = first.Image.OpenRead())
        using (var streamed = new MemoryStream())
        {
            await stream.CopyToAsync(streamed, Token);
            Assert.Equal(data, streamed.ToArray());
        }

        var saved = Path.Combine(output, "nested", "teapot.png");
        await first.Image.SaveAsync(saved, Token);
        Assert.Equal(saved, first.Image.Path);
        var again = await ggen.RunAsync(Image(1), new GGenJobOptions { Id = "kept" }, Token);
        Assert.Equal(saved, again.Image.Path);
        var moved = Path.Combine(output, "moved.png");
        await again.Image.SaveAsync(moved, Token);
        Assert.Equal(moved, first.Image.Path);

        var other = await ggen.RunAsync(Image(3), cancellationToken: Token);
        var overwritten = Path.Combine(output, "overwritten.png");
        await other.Image.SaveAsync(overwritten, Token);
        await first.Image.SaveAsync(overwritten, Token);
        Assert.Throws<IOException>(() => other.Image.Path);

        var unsaved = second.Image.Path;
        await ggen.CloseAsync();
        Assert.False(File.Exists(unsaved), $"{unsaved} outlived close");
        Assert.True(File.Exists(overwritten));
    }

    [Fact]
    public async Task AJobAndItsUnsavedOutputsGoAfterOutputTtl()
    {
        using var dirs = new Dirs();
        var options = dirs.Fake();
        options.OutputTtl = 2;
        await using var ggen = await GGenSession.OpenAsync(options, Token);
        async Task<GGenImage> Run(string id) =>
            (await ggen.RunAsync(Image(1), new GGenJobOptions { Id = id }, Token)).Image;
        var kept = await Run("kept");
        var saved = Path.Combine(dirs.NewDir(), "teapot.png");
        await kept.SaveAsync(saved, Token);
        var unsaved = (await Run("unsaved")).Path;
        var waited = Stopwatch.StartNew();
        while (File.Exists(unsaved))
        {
            Assert.True(waited.Elapsed < TimeSpan.FromSeconds(30), $"{unsaved} outlived OutputTtl");
            await Task.Delay(50, Token);
        }
        Assert.Equal(saved, kept.Path);
        Assert.True(File.Exists(saved));
        Assert.NotEqual(saved, (await Run("kept")).Path);
    }

    [Fact]
    public async Task JobsRunConcurrentlyAndReportStatusAndProgress()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var seen = new List<GGenProgress>();
        var request = Image(1);
        request.Inputs.Steps = 40;
        var image = ggen.RunAsync(request, new Reporter<GGenProgress>(p =>
        {
            lock (seen)
            {
                seen.Add(p);
            }
        }), Token);
        var voice = ggen.RunAsync(Speech(), cancellationToken: Token);
        Assert.Equal(256, (await image).Image.Width);
        Assert.Equal(1, (await voice).Audio.Channels);
        Assert.Equal("queued", seen[0].Status);
        Assert.Contains(seen, p => p.Status == "running" && p.Fraction != null);
    }

    [Fact]
    public async Task JobsRunFromThreadPoolTasks()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var tasks = Enumerable.Range(0, 3).Select(i => Task.Run(async () => (await ggen.RunAsync(Image(i), cancellationToken: Token)).Image.Width)).ToList();
        Assert.All(await Task.WhenAll(tasks), width => Assert.Equal(256, width));
    }

    [Fact]
    public async Task CancellingTheTokenCancelsTheJob()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        using var cancel = new CancellationTokenSource();
        var running = ggen.RunAsync(Rain(), new GGenJobOptions
        {
            Id = "dropped",
            Progress = new Reporter<GGenProgress>(p =>
            {
                if (p.Fraction != null)
                {
                    cancel.Cancel();
                }
            }),
        }, cancel.Token);
        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => running);
        await Support.Code(WaitUntilEnded(ggen, "dropped"), GGenErrorCode.Cancelled);
        await ggen.RunAsync(Image(1), cancellationToken: Token);
        using var timeout = new CancellationTokenSource(TimeSpan.FromMilliseconds(50));
        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => ggen.RunAsync(Rain(), cancellationToken: timeout.Token));
    }

    /// <summary>Resubmits the job of <paramref name="id"/>, which fails with a conflict while the job runs, until it ended.</summary>
    private static async Task<StableAudioAudioGenerateResult> WaitUntilEnded(GGenSession ggen, string id)
    {
        for (var i = 0; i < 500; i++)
        {
            try
            {
                return await ggen.RunAsync(Rain(), new GGenJobOptions { Id = id }, Token);
            }
            catch (GGenException e) when (e.Code == GGenErrorCode.JobConflict)
            {
                await Task.Delay(20, Token);
            }
        }
        throw new TimeoutException($"job {id} still runs");
    }

    [Fact]
    public async Task CloseCancelsRunningJobs()
    {
        using var dirs = new Dirs();
        var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var running = ggen.RunAsync(Rain(), cancellationToken: Token);
        await Task.Delay(100, Token);
        await ggen.CloseAsync();
        await Support.Code(running, GGenErrorCode.Cancelled);
        await ggen.CloseAsync();
        await Support.Code(ggen.RunAsync(Image(1), cancellationToken: Token), GGenErrorCode.ProcessExited);
    }

    [Fact]
    public async Task AProcessThatDiedFailsJobsWithProcessExitedAndItsStderr()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var running = ggen.RunAsync(Rain(), cancellationToken: Token);
        await Task.Delay(100, Token);
        using (var process = Process.GetProcessById(ggen.ProcessId))
        {
            process.Kill();
        }
        var during = await Support.Code(running, GGenErrorCode.ProcessExited);
        var after = await Support.Code(ggen.RunAsync(Image(1), cancellationToken: Token), GGenErrorCode.ProcessExited);
        Assert.Equal(during.Stderr, after.Stderr);
    }

    [Fact]
    public async Task AJobIdResubmittedWhileRunningIsAConflict()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var request = Image(1);
        request.Inputs.Steps = 10;
        var started = new TaskCompletionSource();
        var running = ggen.RunAsync(request, new GGenJobOptions { Id = "same", Progress = new Reporter<GGenProgress>(_ => started.TrySetResult()) }, Token);
        await started.Task;
        await Support.Code(ggen.RunAsync(Image(1), new GGenJobOptions { Id = "same" }, Token), GGenErrorCode.JobConflict);
        await running;
    }

    [Fact]
    public async Task AResultIsTheTypeOfItsKindAndFormats()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var video = new Ltx2VideoGenerate
        {
            Inputs = new() { Prompt = "Steam.", Width = 64, Height = 64, Length = 9 },
        };
        var webm = await ggen.RunAsync(video, cancellationToken: Token);
        Assert.NotNull(webm.Video);
        Assert.Null(webm.Frames);
        Assert.Null(webm.Audio);
        Assert.Null(webm.Image);
        video.Formats = new() { Images = GGenImageFormat.Png };
        var frames = await ggen.RunAsync(video, cancellationToken: Token);
        Assert.Null(frames.Video);
        Assert.Null(frames.Image);
        Assert.Null(frames.Audio);
        Assert.Equal(9, frames.Frames!.Items.Count);
        Assert.Equal(GGenImageFormat.Png, frames.Request.Formats.Images);
        Assert.NotNull(frames.Request.Inputs.Seed);
        Assert.True(frames.Request.Inputs.Steps > 0);
        video.Formats = new() { Image = GGenImageFormat.Png, Frame = 3 };
        var frame = await ggen.RunAsync(video, cancellationToken: Token);
        Assert.Null(frame.Frames);
        Assert.Equal("image/png", frame.Image!.MediaType);
        Assert.Equal(3, frame.Request.Formats.Frame);
        video.Formats = new() { Frames = [0, -1] };
        var beside = await ggen.RunAsync(video, cancellationToken: Token);
        Assert.Equal(9, beside.Video!.Count);
        Assert.Equal(2, beside.Frames!.Items.Count);
        Assert.Equal([0, 8], beside.Request.Formats.Frames!);
        video.Formats = new() { Image = GGenImageFormat.Png };
        var missing = await Assert.ThrowsAsync<GGenException>(() => ggen.RunAsync(video, cancellationToken: Token));
        Assert.Equal("formats.frame", missing.Field);
        video.Formats = new() { Audio = GGenAudioFormat.Ogg };
        var audio = await ggen.RunAsync(video, cancellationToken: Token);
        Assert.Null(audio.Video);
        Assert.Equal("audio/ogg", audio.Audio!.MediaType);
    }

    [Fact]
    public async Task AProgressCallbackThatThrowsCancelsOnlyItsOwnJob()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var thrown = ggen.RunAsync(Rain(), new GGenJobOptions
        {
            Id = "thrown",
            Progress = new Reporter<GGenProgress>(p =>
            {
                if (p.Fraction != null)
                {
                    throw new InvalidOperationException("callback");
                }
            }),
        }, Token);
        await Assert.ThrowsAsync<InvalidOperationException>(() => thrown);
        await ggen.RunAsync(Image(1), cancellationToken: Token);
        await Support.Code(WaitUntilEnded(ggen, "thrown"), GGenErrorCode.Cancelled);
    }

    [Fact]
    public async Task ARequestOverTheSessionLineLimitIsRefusedBeforeSending()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var request = Image(1);
        request.Inputs.Prompt = new string('a', 17 << 20);
        await Support.Code(ggen.RunAsync(request, cancellationToken: Token), GGenErrorCode.PayloadTooLarge);
        await ggen.RunAsync(Image(1), cancellationToken: Token);
    }

    [Fact]
    public async Task RawRequestsTakeMediaPaths()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var raw = new GGenRawRequest("qwen3_tts/audio.speech")
        {
            Inputs = new() { ["prompt"] = "Hello.", ["references"] = new JsonArray(new JsonObject { ["audio"] = Support.Media("voice.wav") }) },
        };
        var result = await ggen.RunAsync(raw, cancellationToken: Token);
        Assert.Equal(1, Assert.IsType<GGenAudio>(result.Outputs["audio"]).Channels);
        Assert.Equal("qwen3_tts/audio.speech", (string?)result.Request["kind"]);
    }

    [Fact]
    public void VideoInputsEncodeAFileOrFrames()
    {
        var request = new MinimaxH3Ref2vaVideoGenerate
        {
            Inputs = new()
            {
                Prompt = "x",
                Videos =
                [
                    "/clip.webm",
                    GGenVideoInput.FromFrames(["/0.png", "/1.png"], 24),
                    GGenVideoInput.FromFrames(["/0.png"], 29.97, "/voice.wav"),
                    new GGenVideoInput { File = "/clip.webm", Frames = ["/0.png"], Fps = 30 },
                ],
            },
        };
        using var buffer = new MemoryStream();
        using (var w = new System.Text.Json.Utf8JsonWriter(buffer))
        {
            request.Write(w);
        }
        var videos = JsonNode.Parse(buffer.ToArray())!["inputs"]!["videos"]!.ToJsonString();
        var root = Path.GetFullPath("/").Replace("\\", "\\\\", StringComparison.Ordinal);
        Assert.Equal(
            $$$"""[{"path":"{{{root}}}clip.webm"},{"fps":24,"frames":[{"path":"{{{root}}}0.png"},{"path":"{{{root}}}1.png"}]},{"audio":{"path":"{{{root}}}voice.wav"},"fps":29.97,"frames":[{"path":"{{{root}}}0.png"}]},{"fps":30,"frames":[{"path":"{{{root}}}0.png"}]}]""",
            videos);
        var decoded = MinimaxH3Ref2vaVideoGenerate.Read(System.Text.Json.JsonDocument.Parse(buffer.ToArray()).RootElement).Inputs.Videos;
        Assert.Equal(Path.GetFullPath("/clip.webm"), decoded[0].File!.Path);
        Assert.Equal(29.97, decoded[2].Fps);
        Assert.Equal(Path.GetFullPath("/voice.wav"), decoded[2].Audio!.Path);
    }

    [Fact]
    public async Task TheRequestOfAResultHasTheUploadOfEachMediaInput()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var result = await ggen.RunAsync(Speech(), cancellationToken: Token);
        var audio = Assert.Single(result.Request.Inputs.References).Audio;
        Assert.Null(audio.Path);
        Assert.StartsWith("sha256:", audio.Upload, StringComparison.Ordinal);
    }

    [Fact]
    public async Task DownloadFalseFetchesNoWeights()
    {
        using var dirs = new Dirs();
        var options = dirs.Fake();
        options.Download = false;
        await using var ggen = await GGenSession.OpenAsync(options, Token);
        await Support.Code(ggen.RunAsync(Image(1), cancellationToken: Token), GGenErrorCode.ModelUnavailable);
    }

    [Fact]
    public async Task DeviceSelectsTheIndexOfADeviceOfTheBackend()
    {
        using var dirs = new Dirs();
        var first = dirs.Fake();
        first.Device = 0;
        await (await GGenSession.OpenAsync(first, Token)).CloseAsync();
        var second = dirs.Fake();
        second.Device = 1;
        var e = await Assert.ThrowsAsync<GGenException>(() => GGenSession.OpenAsync(second, Token));
        Assert.Contains("unavailable device index", e.Message, StringComparison.Ordinal);
    }

    [Fact]
    public async Task BundleTakesBinaryDirAndBackendsTogether()
    {
        using var dirs = new Dirs();
        var cases = new (GGenBundleOptions Options, string Field)[]
        {
            (new GGenBundleOptions { BinaryDir = dirs.NewDir() }, "backends"),
            (new GGenBundleOptions { Backends = { GGenBackend.Cpu } }, "binaryDir"),
        };
        foreach (var (options, field) in cases)
        {
            var e = await Support.Code(GGenSession.BundleAsync(options, Token), GGenErrorCode.InputInvalid);
            Assert.Equal(field, e.Field);
            Assert.Equal("binaryDir, backends: only together", e.Message);
        }
    }

    [Fact]
    public async Task OptionsOfALocalSessionAreRefusedWithUrlAndApiKeyWithoutIt()
    {
        using var dirs = new Dirs();
        var relay = await Support.Code(GGenSession.OpenAsync(new GGenOptions
        {
            BinaryDir = dirs.BinaryDir(),
            Url = "http://127.0.0.1:1",
            Device = 1,
            Backend = GGenBackend.Cpu,
            ModelDirs = { dirs.NewDir() },
        }, Token), GGenErrorCode.InputInvalid);
        Assert.Equal("modelDir", relay.Field);
        Assert.Equal("modelDir, backend, device: only without url", relay.Message);
        var local = await Support.Code(GGenSession.OpenAsync(new GGenOptions { BinaryDir = dirs.BinaryDir(), ApiKey = "secret" }, Token), GGenErrorCode.InputInvalid);
        Assert.Equal("apiKey", local.Field);
    }

    [Fact]
    public async Task HealthReportsTheDeviceAndTheLoadedModelAndFailsOnceClosed()
    {
        using var dirs = new Dirs();
        var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var idle = await ggen.GetHealthAsync(Token);
        Assert.Equal(GGenBackend.Cpu, idle.Backend);
        Assert.Equal(0, idle.Device);
        Assert.Null(idle.Loaded);
        Assert.Equal(GGenBackend.Cpu, ggen.Backend);
        await ggen.RunAsync(Image(1), cancellationToken: Token);
        var loaded = await ggen.GetHealthAsync(Token);
        Assert.Equal("krea2", loaded.Loaded!.Family);
        await ggen.CloseAsync();
        await Assert.ThrowsAsync<GGenException>(() => ggen.GetHealthAsync(Token));
    }

    [Fact]
    public async Task FetchDownloadsTheWeightsOfAKind()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        await ggen.FetchAsync("krea2/image.generate", cancellationToken: Token);
        var e = await Support.Code(ggen.FetchAsync("nope", cancellationToken: Token), GGenErrorCode.Unsupported);
        Assert.Equal("model.kind", e.Field);
    }

    [Fact]
    public async Task AMissingBinaryWithDownloadFalseIsBinaryUnavailable()
    {
        using var dirs = new Dirs();
        foreach (var backend in new GGenBackend?[] { GGenBackend.Cpu, null })
        {
            var options = new GGenOptions { BinaryDir = dirs.NewDir(), Download = false, Backend = backend };
            await Support.Code(GGenSession.OpenAsync(options, Token), GGenErrorCode.BinaryUnavailable);
        }
    }

    [Fact]
    public async Task AnInterruptedStartEndsTheProcess()
    {
        Assert.SkipWhen(Support.IsWindows, "the binary is a shell script");
        using var dirs = new Dirs();
        var dir = dirs.NewDir();
        var exe = Support.Executable(dir, "cpu");
        Directory.CreateDirectory(Path.GetDirectoryName(exe)!);
        var pidFile = Path.Combine(dir, "pid");
        Support.WriteScript(exe, $"#!/bin/sh\n[ \"$1\" = --version ] && {{ echo \"ggen {GGenVersion.Server}\"; exit; }}\necho $$ > {pidFile}\nexec sleep 30\n");
        using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(1));
        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => GGenSession.OpenAsync(new GGenOptions { BinaryDir = dir, Backend = GGenBackend.Cpu }, timeout.Token));
        var pid = int.Parse(File.ReadAllText(pidFile).Trim());
        for (var i = 0; i < 250; i++)
        {
            try
            {
                using var process = Process.GetProcessById(pid);
                if (process.HasExited)
                {
                    return;
                }
            }
            catch (ArgumentException)
            {
                return;
            }
            await Task.Delay(20, Token);
        }
        Assert.Fail($"process {pid} still runs");
    }

    [Fact]
    public async Task HasExitedOnceTheProcessEnds()
    {
        using var dirs = new Dirs();
        var ggen = await GGenSession.OpenAsync(new GGenOptions { BinaryDir = dirs.BinaryDir(), ModelDirs = { dirs.NewDir() }, Backend = GGenBackend.Cpu, Engine = "fake" }, Token);
        Assert.False(ggen.HasExited);
        await ggen.CloseAsync();
        Assert.True(ggen.HasExited);
    }

    [Fact]
    public async Task ABinaryDirThatIsAFileIsBinaryUnavailable()
    {
        using var dirs = new Dirs();
        var file = Path.Combine(dirs.NewDir(), "file");
        File.WriteAllText(file, "");
        await Support.Code(GGenSession.OpenAsync(new GGenOptions { BinaryDir = file, Backend = GGenBackend.Cpu }, Token), GGenErrorCode.BinaryUnavailable);
    }

    [Fact]
    public async Task ASessionThatFailsToStartReportsItsError()
    {
        using var dirs = new Dirs();
        int port;
        using (var listener = new TcpListener(IPAddress.Loopback, 0))
        {
            listener.Start();
            port = ((IPEndPoint)listener.LocalEndpoint).Port;
        }
        await Assert.ThrowsAsync<GGenException>(() => GGenSession.OpenAsync(new GGenOptions { BinaryDir = dirs.BinaryDir(), Url = $"http://127.0.0.1:{port}" }, Token));
    }

    [Fact]
    public async Task UrlRelaysJobsToAServerWithTheApiKey()
    {
        using var dirs = new Dirs();
        using var server = new Server(["--engine", "fake", "--model-dir", dirs.NewDir()], new Dictionary<string, string> { ["GGEN_API_KEY"] = "secret" });
        var url = $"http://127.0.0.1:{server.Port}";
        var bin = dirs.BinaryDir();
        await using (var ggen = await GGenSession.OpenAsync(new GGenOptions { BinaryDir = bin, Url = url, ApiKey = "secret", Download = false }, Token))
        {
            Assert.Equal(256, (await ggen.RunAsync(Image(1), cancellationToken: Token)).Image.Height);
            Assert.Equal("krea2", (await ggen.GetHealthAsync(Token)).Loaded!.Family);
        }
        await Assert.ThrowsAsync<GGenException>(() => GGenSession.OpenAsync(new GGenOptions { BinaryDir = bin, Url = url, ApiKey = "wrong" }, Token));
    }

    [Fact]
    public async Task TheCallersApiKeyIsNotPassedOn()
    {
        using var dirs = new Dirs();
        var bin = dirs.BinaryDir();
        GGenServeOptions Options(string? apiKey) => new() { BinaryDir = bin, ModelDirs = { dirs.NewDir() }, Backend = GGenBackend.Cpu, Engine = "fake", ApiKey = apiKey };
        Environment.SetEnvironmentVariable("GGEN_API_KEY", "secret");
        try
        {
            await using (var open = await GGenSession.ServeAsync(Options(null), Token))
            {
                await using var ggen = await GGenSession.OpenAsync(new GGenOptions { BinaryDir = bin, Url = open.Url }, Token);
            }
            await using var keyed = await GGenSession.ServeAsync(Options("secret"), Token);
            var refused = await Assert.ThrowsAsync<GGenException>(() => GGenSession.OpenAsync(new GGenOptions { BinaryDir = bin, Url = keyed.Url }, Token));
            Assert.Equal(GGenErrorCode.Unauthorized, refused.Code);
        }
        finally
        {
            Environment.SetEnvironmentVariable("GGEN_API_KEY", null);
        }
    }

    [Fact]
    public async Task AnEmptyApiKeyStartsNoServer()
    {
        using var dirs = new Dirs();
        var refused = await Assert.ThrowsAsync<GGenException>(() => GGenSession.ServeAsync(new GGenServeOptions { BinaryDir = dirs.BinaryDir(), ModelDirs = { dirs.NewDir() }, Backend = GGenBackend.Cpu, Engine = "fake", ApiKey = "" }, Token));
        Assert.Equal((GGenErrorCode.InputInvalid, "apiKey"), (refused.Code, refused.Field));
    }

    [Fact]
    public async Task ServeStartsAServerThatUrlRelaysToAndCloseEndsIt()
    {
        using var dirs = new Dirs();
        var bin = dirs.BinaryDir();
        var server = await GGenSession.ServeAsync(new GGenServeOptions
        {
            BinaryDir = bin,
            ModelDirs = { dirs.NewDir() },
            Backend = GGenBackend.Cpu,
            Engine = "fake",
            Host = "0.0.0.0",
            ApiKey = "secret",
        }, Token);
        await using (server)
        {
            Assert.Equal(GGenBackend.Cpu, server.Backend);
            Assert.Equal("0.0.0.0", server.Host);
            Assert.Equal($"http://127.0.0.1:{server.Port}", server.Url);
            await using var ggen = await GGenSession.OpenAsync(new GGenOptions { BinaryDir = bin, Url = server.Url, ApiKey = "secret" }, Token);
            Assert.Equal(256, (await ggen.RunAsync(Image(1), cancellationToken: Token)).Image.Height);
        }
        await server.Exited;
        Assert.False(Alive(server.ProcessId));
    }

    [Fact]
    public async Task AServerThatFailsToStartReportsItsError()
    {
        using var dirs = new Dirs();
        var options = new GGenServeOptions { BinaryDir = dirs.BinaryDir(), Backend = GGenBackend.Cpu, Engine = "fake", Host = "localhost" };
        var e = await Support.Code(GGenSession.ServeAsync(options, Token), GGenErrorCode.ProcessExited);
        Assert.Contains("localhost", e.Stderr);
    }

    [Fact]
    public async Task AServerWhoseFirstLineIsNotTheListeningEventIsProcessExited()
    {
        Assert.SkipWhen(Support.IsWindows, "the binary is a shell script");
        using var dirs = new Dirs();
        var dir = dirs.NewDir();
        var exe = Support.Executable(dir, "cpu");
        Directory.CreateDirectory(Path.GetDirectoryName(exe)!);
        Support.WriteScript(exe, $"#!/bin/sh\n[ \"$1\" = --version ] && {{ echo \"ggen {GGenVersion.Server}\"; exit; }}\necho null\nexec sleep 60\n");
        await Support.Code(GGenSession.ServeAsync(new GGenServeOptions { BinaryDir = dir, Backend = GGenBackend.Cpu }, Token), GGenErrorCode.ProcessExited);
    }

    [Fact]
    public async Task AServerThatExitsOnItsOwnFailsExited()
    {
        using var dirs = new Dirs();
        var server = await GGenSession.ServeAsync(new GGenServeOptions
        {
            BinaryDir = dirs.BinaryDir(),
            ModelDirs = { dirs.NewDir() },
            Backend = GGenBackend.Cpu,
            Engine = "fake",
        }, Token);
        using (var process = Process.GetProcessById(server.ProcessId))
        {
            process.Kill();
        }
        await Support.Code(server.Exited, GGenErrorCode.ProcessExited);
        await server.CloseAsync();
    }

    [Fact]
    public async Task AJobIdThatIsNotUtf8IsRefused()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        foreach (var id in new[] { "\ud800", "a\udc00", "\udc00\ud800" })
        {
            var e = await Support.Code(ggen.RunAsync(Image(1), new GGenJobOptions { Id = id }, Token), GGenErrorCode.InputInvalid);
            Assert.Equal("id", e.Field);
        }
        var refused = await Support.Code(ggen.RunAsync(Image(1), new GGenJobOptions { Id = "\ud83c\udf27" }, Token), GGenErrorCode.InputInvalid);
        Assert.Equal("invalid jobId", refused.Message);
    }

    private static bool Alive(int pid)
    {
        try
        {
            using var process = Process.GetProcessById(pid);
            return !process.HasExited;
        }
        catch (ArgumentException)
        {
            return false;
        }
    }

    [Fact]
    public async Task AnUnknownKindIsRejected()
    {
        using var dirs = new Dirs();
        await using var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var raw = new GGenRawRequest("constructor") { Inputs = new() { ["prompt"] = "x" } };
        await Assert.ThrowsAsync<GGenException>(() => ggen.RunAsync(raw, cancellationToken: Token));
    }

    [Fact]
    public async Task ASaveThatFailsLeavesTheTargetAlone()
    {
        using var dirs = new Dirs();
        var ggen = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var result = await ggen.RunAsync(Image(1), cancellationToken: Token);
        await ggen.CloseAsync();
        var target = Path.Combine(dirs.NewDir(), "teapot.png");
        File.WriteAllText(target, "kept");
        await Assert.ThrowsAnyAsync<IOException>(() => result.Image.SaveAsync(target, Token));
        Assert.Equal("kept", File.ReadAllText(target));
        Assert.Equal([target], Directory.GetFiles(Path.GetDirectoryName(target)!));
    }

    [Fact]
    public async Task AnOutputSavedOverByAnotherSessionHasNoPath()
    {
        using var dirs = new Dirs();
        await using var first = await GGenSession.OpenAsync(dirs.Fake(), Token);
        await using var second = await GGenSession.OpenAsync(dirs.Fake(), Token);
        var target = Path.Combine(dirs.NewDir(), "teapot.png");
        var a = await first.RunAsync(Image(1), cancellationToken: Token);
        await a.Image.SaveAsync(target, Token);
        var b = await second.RunAsync(Image(2), cancellationToken: Token);
        await b.Image.SaveAsync(target, Token);
        Assert.Throws<IOException>(() => a.Image.Path);
        Assert.Equal(target, b.Image.Path);
    }

    [Theory]
    [InlineData("{}")]
    [InlineData("""{"loras":[]}""")]
    public void LorasLeftOutAndEmptyLorasAreSentAsTheyAre(string json)
    {
        using var component = JsonDocument.Parse(json);
        using var sent = new MemoryStream();
        using (var writer = new Utf8JsonWriter(sent))
        {
            GGenComponentWithLoras.Read(component.RootElement).Write(writer);
        }
        Assert.Equal(json, Encoding.UTF8.GetString(sent.ToArray()));
    }
}
