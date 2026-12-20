using System.IO;
using System.Text.RegularExpressions;
using UnrealBuildTool;

public class GGen : ModuleRules
{
    public GGen(ReadOnlyTargetRules Target) : base(Target)
    {
        // The C++ client's sources are compiled one by one, apart from the engine's headers.
        PCHUsage = PCHUsageMode.NoPCHs;
        bUseUnity = false;
        bEnableExceptions = true;
        CppStandard = CppStandardVersion.Cpp20;

        string Client = Path.Combine(ModuleDirectory, "..", "ThirdParty", "ggen");
        if (!Directory.Exists(Path.Combine(Client, "src")))
        {
            throw new BuildException("Source/ThirdParty/ggen is missing: run Scripts/vendor.py in the plugin");
        }
        PrivateIncludePaths.Add(Client);
        PrivateIncludePaths.Add(Path.Combine(Client, "include"));
        PrivateIncludePaths.Add(Path.Combine(Client, "third_party"));

        if (Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
            || Target.Platform == UnrealTargetPlatform.LinuxArm64)
        {
            // libc++ before LLVM 20, Apple's included, puts std::stop_token behind this.
            PrivateDefinitions.Add("_LIBCPP_ENABLE_EXPERIMENTAL=1");
        }

        PublicDependencyModuleNames.AddRange(new[] { "Core", "CoreUObject", "Engine", "MediaAssets" });
        PrivateDependencyModuleNames.AddRange(new[] { "AudioExtensions", "HTTP" });
        if (Target.bBuildEditor)
        {
            PrivateDependencyModuleNames.Add("UnrealEd");
        }

        StageBundle(Target, ServerVersion(Client));
    }

    private static string ServerVersion(string Client)
    {
        string Header = System.IO.File.ReadAllText(Path.Combine(Client, "include", "ggen", "version.hpp"));
        Match Found = Regex.Match(Header, "server_version = \"([^\"]+)\"");
        if (!Found.Success)
        {
            throw new BuildException("Source/ThirdParty/ggen/include/ggen/version.hpp has no server_version");
        }
        return Found.Groups[1].Value;
    }

    private void StageBundle(ReadOnlyTargetRules Target, string Version)
    {
        if (Target.ProjectFile == null)
        {
            return;
        }
        // Bundle touches this, so the build lists the bundle's files again.
        string Stamp = Path.Combine(Target.ProjectFile.Directory.FullName, "Intermediate", "GGen", "Bundle.stamp");
        if (!System.IO.File.Exists(Stamp))
        {
            Directory.CreateDirectory(Path.GetDirectoryName(Stamp));
            System.IO.File.WriteAllText(Stamp, "");
        }
        ExternalDependencies.Add(Stamp);

        string Platform;
        if (Target.Platform == UnrealTargetPlatform.Win64)
        {
            Platform = "windows-x86_64";
        }
        else if (Target.Platform == UnrealTargetPlatform.Linux)
        {
            Platform = "linux-x86_64";
        }
        else if (Target.Platform == UnrealTargetPlatform.LinuxArm64)
        {
            Platform = "linux-arm64";
        }
        else if (Target.Platform == UnrealTargetPlatform.Mac)
        {
            Platform = "darwin-arm64";
        }
        else
        {
            return;
        }
        string Project = Target.ProjectFile.Directory.FullName;
        string Bin = Path.Combine(Project, "GGen", "bin", Version);
        if (Directory.Exists(Bin))
        {
            Stage(Project, Path.Combine(Bin, "manifest.json"));
            foreach (string Dir in Directory.GetDirectories(Bin, Platform + "-*"))
            {
                StageTree(Project, Dir);
            }
        }
        StageTree(Project, Path.Combine(Project, "GGen", "models"));
    }

    private void StageTree(string Project, string Dir)
    {
        if (!Directory.Exists(Dir))
        {
            return;
        }
        foreach (string File in Directory.GetFiles(Dir, "*", SearchOption.AllDirectories))
        {
            Stage(Project, File);
        }
    }

    private void Stage(string Project, string File)
    {
        if (System.IO.File.Exists(File))
        {
            string Relative = Path.GetRelativePath(Project, File).Replace('\\', '/');
            RuntimeDependencies.Add("$(ProjectDir)/" + Relative, StagedFileType.NonUFS);
        }
    }
}
