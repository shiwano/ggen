#nullable enable

namespace UnityEngine
{
    public class Object
    {
        public string name { get; set; } = "";

        public static void Destroy(Object obj) { }

        public static void DestroyImmediate(Object obj) { }
    }

    public static class Application
    {
        public static string streamingAssetsPath => "";

        public static bool isPlaying => false;

        public static bool isEditor => false;

        public static event System.Action? quitting;

        internal static void Quit() => quitting?.Invoke();
    }

    public enum TextureFormat
    {
        RGBA32,
    }

    public class Texture2D : Object
    {
        public Texture2D(int width, int height, TextureFormat textureFormat, bool mipChain, bool linear) { }

        public int width => 0;

        public int height => 0;
    }

    public static class ImageConversion
    {
        public static bool LoadImage(this Texture2D tex, byte[] data) => true;
    }

    public class AudioClip : Object
    {
        public int channels => 0;

        public int frequency => 0;

        public float length => 0;
    }

    public enum AudioType
    {
        WAV,
        OGGVORBIS,
    }
}

namespace Unity.Scripting.LifecycleManagement
{
    public sealed class NoAutoStaticsCleanupAttribute : System.Attribute { }
}

namespace UnityEngine.Networking
{
    public class UnityWebRequestAsyncOperation
    {
        public bool isDone => true;
    }

    public class UnityWebRequest : System.IDisposable
    {
        public enum Result
        {
            InProgress,
            Success,
        }

        public Result result => Result.Success;

        public string error => "";

        public UnityWebRequestAsyncOperation SendWebRequest() => new UnityWebRequestAsyncOperation();

        public void Abort() { }

        public void Dispose() { }
    }

    public static class UnityWebRequestMultimedia
    {
        public static UnityWebRequest GetAudioClip(string uri, AudioType audioType) => new UnityWebRequest();
    }

    public static class DownloadHandlerAudioClip
    {
        public static AudioClip GetContent(UnityWebRequest www) => new AudioClip();
    }
}

namespace UnityEditor
{
    public static class AssemblyReloadEvents
    {
        public static event System.Action? beforeAssemblyReload;

        internal static void Reload() => beforeAssemblyReload?.Invoke();
    }

    public enum BuildTarget
    {
        StandaloneOSX,
        StandaloneLinux64,
    }
}

namespace UnityEditor.Build
{
    public interface IOrderedCallback
    {
        int callbackOrder { get; }
    }

    public interface IPostprocessBuildWithReport : IOrderedCallback
    {
        void OnPostprocessBuild(Reporting.BuildReport report);
    }
}

namespace UnityEditor.Build.Reporting
{
    public class BuildSummary
    {
        public string outputPath => "";

        public BuildTarget platform => BuildTarget.StandaloneOSX;
    }

    public class BuildReport
    {
        public BuildSummary summary => new BuildSummary();
    }
}
