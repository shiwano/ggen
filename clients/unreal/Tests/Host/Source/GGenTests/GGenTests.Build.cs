using UnrealBuildTool;

public class GGenTests : ModuleRules
{
    public GGenTests(ReadOnlyTargetRules Target) : base(Target)
    {
        PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
        PrivateDependencyModuleNames.AddRange(new[] { "Core", "CoreUObject", "Engine", "GGen", "MediaAssets" });
    }
}
