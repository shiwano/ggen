#nullable enable

using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using NUnit.Framework;
using UnityEngine;

namespace GGen
{
    public sealed class GGenUnityTests
    {
        private static readonly string TestDir = Path.GetFullPath(Path.Combine("Library", "GGenTests"));

        private static readonly GGenBackend Backend =
            RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? GGenBackend.Metal : GGenBackend.Cpu;

        private GGenSession? _session;

        private static GGenOptions FakeOptions() => new()
        {
            BinaryDir = Path.Combine(TestDir, "bin"),
            ModelDirs = { Path.Combine(TestDir, "models") },
            Backend = Backend,
            Engine = "fake",
        };

        private static Krea2ImageGenerate Image() => new()
        {
            Inputs = new() { Prompt = "A white ceramic teapot.", Width = 256, Height = 320 },
        };

        private static Ltx2VideoGenerate Video() => new()
        {
            Inputs = new() { Prompt = "Rain.", Width = 64, Height = 32 },
            Params = new() { Length = 9, Fps = 24 },
        };

        private static StableAudioAudioGenerate Audio() => new()
        {
            Inputs = new() { Prompt = "Rain." },
            Params = new() { Duration = 0.5 },
        };

        private async Task<GGenSession> Open() => _session = await GGenUnity.OpenAsync(FakeOptions());

        private static async Task<T> Throws<T>(Func<Task> action) where T : Exception
        {
            try
            {
                await action();
            }
            catch (T e)
            {
                return e;
            }
            throw new AssertionException($"expected {typeof(T).Name}");
        }

        [TearDown]
        public void Close()
        {
            _session?.Dispose();
            _session = null;
        }

        [Test]
        public async Task OpenFailsWithBinaryUnavailableWhenTheBinaryIsMissingAndDownloadsAreOff()
        {
            var options = FakeOptions();
            options.BinaryDir = Path.Combine(TestDir, "empty");
            options.Download = false;
            var e = await Throws<GGenException>(async () => _session = await GGenUnity.OpenAsync(options));
            Assert.AreEqual(GGenErrorCode.BinaryUnavailable, e.Code);
        }

        [Test]
        public void HasBundledBackendOnlyForABackendOfThisPlatform()
        {
            var binaryDir = Path.Combine(TestDir, "bundle");
            if (Directory.Exists(binaryDir))
            {
                Directory.Delete(binaryDir, recursive: true);
            }
            var versionDir = Path.Combine(binaryDir, GGenVersion.Server);
            var windows = RuntimeInformation.IsOSPlatform(OSPlatform.Windows);
            var own = windows ? "windows-x86_64-cpu"
                : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "darwin-arm64-metal"
                : "linux-x86_64-cpu";
            var other = windows ? "linux-x86_64-cpu" : "windows-x86_64-cpu";
            Directory.CreateDirectory(Path.Combine(versionDir, other, "bin"));
            File.WriteAllText(Path.Combine(versionDir, other, "bin", windows ? "ggen" : "ggen.exe"), "");
            Assert.IsFalse(GGenUnity.HasBundledBackend(binaryDir));
            Directory.CreateDirectory(Path.Combine(versionDir, own, "bin"));
            File.WriteAllText(Path.Combine(versionDir, own, "bin", windows ? "ggen.exe" : "ggen"), "");
            Assert.IsTrue(GGenUnity.HasBundledBackend(binaryDir));
        }

        [Test]
        public void BundledKeepsEveryOptionWithoutABundle()
        {
            var options = new GGenOptions
            {
                ModelDirs = { "models" },
                BinaryDir = "bin",
                PruneBinaries = false,
                Backend = GGenBackend.Vulkan,
                Device = 1,
                Download = false,
                Engine = "fake",
                HfToken = "hf",
                CivitaiToken = "civitai",
                Url = "http://localhost:1",
                ApiKey = "key",
                Runpod = new GGenRunpodOptions(),
                ProvisionProgress = new Progress<GGenProvision>(),
                DownloadProgress = new Progress<GGenDownloadProgress>(),
            };
            var properties = typeof(GGenOptions).GetProperties(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic);
            properties.Single(p => p.Name == "Releases").SetValue(options, "https://releases.invalid");
            var defaults = new GGenOptions();
            var missing = Path.Combine(TestDir, "missing");
            var bundled = GGenUnity.Bundled(options, missing, missing);
            Assert.AreNotSame(options, bundled);
            Assert.AreNotSame(options.ModelDirs, bundled.ModelDirs);
            CollectionAssert.AreEqual(options.ModelDirs, bundled.ModelDirs);
            foreach (var property in properties.Where(p => p.Name != nameof(GGenOptions.ModelDirs)))
            {
                Assert.AreNotEqual(property.GetValue(defaults), property.GetValue(options), $"{property.Name} is not set");
                Assert.AreEqual(property.GetValue(options), property.GetValue(bundled), property.Name);
            }
        }

        [Test]
        public async Task OpenStartsASessionOnTheFakeEngine()
        {
            var session = await Open();
            Assert.AreEqual(GGenBackend.Cpu, session.Backend);
        }

        [Test]
        public async Task ConvertsAnImageToATextureOfItsSize()
        {
            var session = await Open();
            var result = await session.GenerateAsync(Image());
            var texture = result.Image.ToTexture2D();
            try
            {
                Assert.AreEqual(256, texture.width);
                Assert.AreEqual(320, texture.height);
            }
            finally
            {
                UnityEngine.Object.DestroyImmediate(texture);
            }
        }

        [Test]
        public async Task ConvertsEachFrameToATexture()
        {
            var session = await Open();
            var video = Video();
            video.Formats = new() { Images = GGenImageFormat.Png };
            var result = await session.GenerateAsync(video);
            Assert.AreEqual(9, result.Frames!.Items.Count);
            foreach (var frame in result.Frames.Items)
            {
                var texture = frame.ToTexture2D();
                Assert.AreEqual(64, texture.width);
                Assert.AreEqual(32, texture.height);
                UnityEngine.Object.DestroyImmediate(texture);
            }
        }

        [Test]
        public async Task ConvertsAnAudioToAClipOfItsLength()
        {
            var session = await Open();
            var result = await session.GenerateAsync(Audio());
            var clip = await result.Audio.ToAudioClipAsync();
            try
            {
                Assert.AreEqual(result.Audio.Channels, clip.channels);
                Assert.AreEqual(result.Audio.SampleRate, clip.frequency);
                Assert.AreEqual(0.5f, clip.length, 0.01f);
            }
            finally
            {
                UnityEngine.Object.DestroyImmediate(clip);
            }
        }

        [Test]
        public async Task ToAudioClipAsyncThrowsWhenCancelled()
        {
            var session = await Open();
            var result = await session.GenerateAsync(Audio());
            using var cancel = new CancellationTokenSource();
            cancel.Cancel();
            await Throws<OperationCanceledException>(() => result.Audio.ToAudioClipAsync(cancel.Token));
        }

        [Test]
        public async Task GivesAVideoAsAFileToPlay()
        {
            var session = await Open();
            var result = await session.GenerateAsync(Video());
            FileAssert.Exists(result.Video!.Path);
        }

        [Test]
        public async Task ToTexture2DThrowsForAFileThatIsNotAnImage()
        {
            var session = await Open();
            var result = await session.GenerateAsync(Audio());
            var image = await session.GenerateAsync(Image());
            File.Copy(result.Audio.Path, image.Image.Path, overwrite: true);
            await Throws<IOException>(() => Task.FromResult(image.Image.ToTexture2D()));
        }

        [Test]
        public async Task ReportsAnInvalidRequestWithItsField()
        {
            var session = await Open();
            var video = Video();
            video.Params.Length = 4;
            var e = await Throws<GGenException>(() => session.GenerateAsync(video));
            Assert.AreEqual(GGenErrorCode.InputInvalid, e.Code);
            Assert.AreEqual("params.length", e.Field);
        }

        [Test]
        public async Task ReportsAFailedJobWithItsMessage()
        {
            var session = await Open();
            var image = Image();
            image.Inputs.Prompt = "fail: boom";
            var e = await Throws<GGenException>(() => session.GenerateAsync(image));
            Assert.AreEqual(GGenErrorCode.Internal, e.Code);
            StringAssert.Contains("boom", e.Message);
        }

        [Test]
        public async Task CancelsAJob()
        {
            var session = await Open();
            var image = Image();
            image.Params.Steps = 1000;
            using var cancel = new CancellationTokenSource();
            var running = session.GenerateAsync(image, cancellationToken: cancel.Token);
            cancel.Cancel();
            await Throws<OperationCanceledException>(() => running);
        }

        [Test]
        public async Task KeepsASavedOutputAndRemovesAnUnsavedOneAtClose()
        {
            var session = await Open();
            var saved = await session.GenerateAsync(Image());
            var unsaved = await session.GenerateAsync(Image());
            var outDir = Path.Combine(TestDir, "out");
            if (Directory.Exists(outDir))
            {
                Directory.Delete(outDir, recursive: true);
            }
            var path = Path.Combine(outDir, "nested", "saved.png");
            var origin = saved.Image.Path;
            await saved.Image.SaveAsync(path);
            Assert.AreEqual(Path.GetFullPath(path), Path.GetFullPath(saved.Image.Path));
            FileAssert.DoesNotExist(origin);
            UnityEngine.Object.DestroyImmediate(saved.Image.ToTexture2D());
            var unsavedPath = unsaved.Image.Path;
            await session.CloseAsync();
            FileAssert.Exists(path);
            FileAssert.DoesNotExist(unsavedPath);
        }
    }
}
