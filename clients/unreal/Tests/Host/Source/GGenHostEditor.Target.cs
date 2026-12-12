using UnrealBuildTool;

public class GGenHostEditorTarget : TargetRules
{
    public GGenHostEditorTarget(TargetInfo Target) : base(Target)
    {
        Type = TargetType.Editor;
        DefaultBuildSettings = BuildSettingsVersion.Latest;
        IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
        ExtraModuleNames.Add("GGenTests");
    }
}
