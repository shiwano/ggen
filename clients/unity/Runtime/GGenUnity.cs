#nullable enable

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using UnityEngine;
#if UNITY_6000_5_OR_NEWER
using Unity.Scripting.LifecycleManagement;
#endif

namespace GGen
{
    /// <summary>Opens sessions that use the ggen bundled in <c>StreamingAssets</c> and close with play mode.</summary>
#if UNITY_6000_5_OR_NEWER
    [NoAutoStaticsCleanup]
#endif
    public static class GGenUnity
    {
        private static readonly List<(GGenSession Session, bool Playing)> Sessions = new List<(GGenSession, bool)>();
        private static CancellationTokenSource PlayMode = new CancellationTokenSource();
        private static CancellationTokenSource Domain = new CancellationTokenSource();
        private static readonly MethodInfo CloneMethod =
            typeof(object).GetMethod("MemberwiseClone", BindingFlags.Instance | BindingFlags.NonPublic)!;

        static GGenUnity()
        {
            Application.quitting += () => CloseAll(playingOnly: true);
#if UNITY_EDITOR
            UnityEditor.AssemblyReloadEvents.beforeAssemblyReload += () => CloseAll(playingOnly: false);
#endif
        }

        /// <summary><c>StreamingAssets/ggen</c>, which holds <see cref="BundledBinaryDir"/> and <see cref="BundledModelDir"/>.</summary>
        public static string BundleDir => Path.Combine(Application.streamingAssetsPath, "ggen");

        /// <summary><c>StreamingAssets/ggen/bin</c>, the <c>binaryDir</c> of a bundle.</summary>
        public static string BundledBinaryDir => Path.Combine(BundleDir, "bin");

        /// <summary><c>StreamingAssets/ggen/models</c>, the <c>modelDir</c> of a bundle.</summary>
        public static string BundledModelDir => Path.Combine(BundleDir, "models");

        public static Task<GGenSession> OpenAsync(CancellationToken cancellationToken = default) =>
            OpenAsync(new GGenOptions(), cancellationToken);

        /// <summary>
        /// Opens a session with <see cref="GGenSession.OpenAsync(GGenOptions, CancellationToken)"/>.
        /// In a player whose <paramref name="options"/> sets neither <c>Url</c> nor <c>Runpod</c>, it runs the bundle without
        /// downloading when <see cref="BundledBinaryDir"/> holds a backend of this platform for <c>GGenVersion.Server</c> and
        /// <c>BinaryDir</c> is unset, and uses <see cref="BundledModelDir"/> when it exists and <c>ModelDirs</c> is empty. A session opened in play
        /// mode is disposed when play mode ends, and every session before an assembly reload; an
        /// open still running then is cancelled.
        /// </summary>
        public static async Task<GGenSession> OpenAsync(GGenOptions options, CancellationToken cancellationToken = default)
        {
            var playing = Application.isPlaying;
            var ending = playing ? PlayMode.Token : Domain.Token;
            using var linked = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken, ending);
            if (!Application.isEditor && options.Url == null && options.Runpod == null)
            {
                options = Bundled(options, BundledBinaryDir, BundledModelDir);
            }
            var session = await GGenSession.OpenAsync(options, linked.Token).ConfigureAwait(false);
            lock (Sessions)
            {
                if (!ending.IsCancellationRequested)
                {
                    Sessions.RemoveAll(s => Exited(s.Session));
                    Sessions.Add((session, playing));
                    return session;
                }
            }
            session.Dispose();
            throw new OperationCanceledException(ending);
        }

        /// <summary>Whether <c>&lt;binaryDir&gt;/&lt;GGenVersion.Server&gt;</c> holds the ggen executable of a backend of this platform.</summary>
        internal static bool HasBundledBackend(string binaryDir)
        {
            var os = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "windows"
                : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "darwin"
                : RuntimeInformation.IsOSPlatform(OSPlatform.Linux) ? "linux"
                : null;
            var arch = RuntimeInformation.ProcessArchitecture switch
            {
                Architecture.X64 => "x86_64",
                Architecture.Arm64 => "arm64",
                _ => null,
            };
            if (os == null || arch == null)
            {
                return false;
            }
            var executable = os == "windows" ? "ggen.exe" : "ggen";
            var versionDir = Path.Combine(binaryDir, GGenVersion.Server);
            return new[] { "cuda", "rocm", "vulkan", "metal", "cpu" }
                .Any(backend => File.Exists(Path.Combine(versionDir, $"{os}-{arch}-{backend}", "bin", executable)));
        }

        internal static GGenOptions Bundled(GGenOptions options, string binaryDir, string modelDir)
        {
            var copy = (GGenOptions)CloneMethod.Invoke(options, null)!;
            copy.ModelDirs = options.ModelDirs.Count > 0 || !Directory.Exists(modelDir) ? options.ModelDirs.ToList() : new List<string> { modelDir };
            if (options.BinaryDir == null && HasBundledBackend(binaryDir))
            {
                MarkExecutable(binaryDir);
                copy.BinaryDir = binaryDir;
                copy.Download = false;
            }
            return copy;
        }

        private static bool Exited(GGenSession session)
        {
            try
            {
                using var process = Process.GetProcessById(session.ProcessId);
                return process.HasExited;
            }
            catch (Exception e) when (e is ArgumentException or InvalidOperationException)
            {
                return true;
            }
        }

        private static void CloseAll(bool playingOnly)
        {
            List<GGenSession> closing;
            lock (Sessions)
            {
                PlayMode.Cancel();
                PlayMode = new CancellationTokenSource();
                if (!playingOnly)
                {
                    Domain.Cancel();
                    Domain = new CancellationTokenSource();
                }
                closing = Sessions.Where(s => s.Playing || !playingOnly).Select(s => s.Session).ToList();
                Sessions.RemoveAll(s => s.Playing || !playingOnly);
            }
            foreach (var session in closing)
            {
                session.Dispose();
            }
        }

        /// <summary>Sets the executable bit of the binaries under <c>&lt;binaryDir&gt;/&lt;GGenVersion.Server&gt;</c> outside Windows.</summary>
        internal static void MarkExecutable(string binaryDir)
        {
            var versionDir = Path.Combine(binaryDir, GGenVersion.Server);
            if (RuntimeInformation.IsOSPlatform(OSPlatform.Windows) || !Directory.Exists(versionDir))
            {
                return;
            }
            foreach (var dir in Directory.GetDirectories(versionDir))
            {
                var bin = dir.EndsWith("-probe") ? dir : Path.Combine(dir, "bin");
                if (!Directory.Exists(bin))
                {
                    continue;
                }
                foreach (var file in Directory.GetFiles(bin))
                {
                    Chmod(file, 0b111_101_101);
                }
            }
        }

        [DllImport("libc", EntryPoint = "chmod", SetLastError = true)]
        private static extern int Chmod(string path, uint mode);
    }
}
