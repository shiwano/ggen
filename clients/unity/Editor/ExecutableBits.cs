using System.IO;
using UnityEditor;
using UnityEditor.Build;
using UnityEditor.Build.Reporting;

namespace GGen
{
    internal sealed class ExecutableBits : IPostprocessBuildWithReport
    {
        public int callbackOrder => 0;

        public void OnPostprocessBuild(BuildReport report)
        {
            var output = report.summary.outputPath;
            string data;
            switch (report.summary.platform)
            {
                case BuildTarget.StandaloneOSX:
                    data = Path.Combine(output, "Contents", "Resources", "Data");
                    break;
                case BuildTarget.StandaloneLinux64:
                    data = Path.Combine(Path.GetDirectoryName(output) ?? "", Path.GetFileNameWithoutExtension(output) + "_Data");
                    break;
                default:
                    return;
            }
            GGenUnity.MarkExecutable(Path.Combine(data, "StreamingAssets", "ggen", "bin"));
        }
    }
}
