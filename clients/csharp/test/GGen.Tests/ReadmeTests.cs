using System.Text.RegularExpressions;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;

namespace GGen.Tests;

public class ReadmeTests
{
    /// <summary>
    /// Compiles the C# blocks of this package's README and of the C# section of the ggen README; a
    /// block without a class is the body of an async method, after its <c>using</c> directives.
    /// </summary>
    [Fact]
    public void TheCSharpExamplesOfTheReadmesCompile()
    {
        var block = new Regex("(?ms)^```csharp\n(.*?)^```$");
        var root = File.ReadAllText(Path.Combine(Support.Root, "README.md"));
        var section = Regex.Match(root, "(?ms)^### C#\n(.*?)^### ").Groups[1].Value;
        var package = File.ReadAllText(Path.Combine(Support.Root, "clients/csharp/README.md"));
        var sources = new[] { section, package }
            .SelectMany(text =>
            {
                var blocks = block.Matches(text).Select(m => m.Groups[1].Value).ToList();
                Assert.NotEmpty(blocks);
                return blocks;
            })
            .Select((source, i) =>
            {
                if (source.Contains("class ", StringComparison.Ordinal))
                {
                    return source;
                }
                var lines = source.Split('\n');
                var usings = lines.TakeWhile(l => l.StartsWith("using ", StringComparison.Ordinal) && l.EndsWith(';') || l.Length == 0).ToList();
                var body = string.Join("\n", lines.Skip(usings.Count));
                return $"{string.Join("\n", usings)}\nusing GGen;\n\nstatic class Example{i}\n{{\n    static async System.Threading.Tasks.Task Run()\n    {{\n{body}\n    }}\n}}\n";
            })
            .Append("global using System;\nglobal using System.IO;\nglobal using System.Linq;\nglobal using System.Threading;\nglobal using System.Threading.Tasks;\nglobal using System.Collections.Generic;\n")
            .Select(source => CSharpSyntaxTree.ParseText(source, new CSharpParseOptions(LanguageVersion.Latest)))
            .ToList();
        var references = ((string)AppContext.GetData("TRUSTED_PLATFORM_ASSEMBLIES")!).Split(Path.PathSeparator)
            .Append(typeof(GGenSession).Assembly.Location)
            .Select(path => MetadataReference.CreateFromFile(path));
        var compilation = CSharpCompilation.Create(
            "Readme",
            sources,
            references,
            new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, nullableContextOptions: NullableContextOptions.Enable));
        var errors = compilation.GetDiagnostics(TestContext.Current.CancellationToken).Where(d => d.Severity == DiagnosticSeverity.Error).ToList();
        Assert.True(errors.Count == 0, string.Join("\n", errors));
    }
}
