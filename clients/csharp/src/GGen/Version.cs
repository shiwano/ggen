using System.Reflection;

namespace GGen;

public static class GGenVersion
{
    /// <summary>The version of the ggen server this package runs.</summary>
    public const string Server = "0.1.10";

    /// <summary>The version of this package.</summary>
    public static string Package { get; } =
        typeof(GGenVersion).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion ?? "";
}
