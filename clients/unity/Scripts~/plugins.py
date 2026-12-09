import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

UNITY = Path(__file__).resolve().parent.parent
CSHARP = UNITY.parent / "csharp"
PLUGINS = UNITY / "Plugins"
ROOT = UNITY.parent.parent
FILES = [
    "GGen.dll",
    "GGen.xml",
    "Microsoft.Bcl.AsyncInterfaces.dll",
    "System.IO.Pipelines.dll",
    "System.Runtime.CompilerServices.Unsafe.dll",
    "System.Text.Encodings.Web.dll",
    "System.Text.Json.dll",
]
DOTNET_LICENSE = """# Third Party Notices

## .NET

`Plugins/` holds these assemblies of [.NET](https://github.com/dotnet/runtime):
{assemblies}

The MIT License (MIT)

Copyright (c) .NET Foundation and Contributors

All rights reserved.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

### Third-party notices of .NET

```text
{notices}
```
"""


def notices(temp: Path) -> str:
    assets = json.loads((temp / "artifacts/obj/GGen/project.assets.json").read_text(encoding="utf-8"))
    folder = Path(next(iter(assets["packageFolders"])))
    library = next(key for key in assets["libraries"] if key.startswith("System.Text.Json/"))
    path = folder / assets["libraries"][library]["path"] / "THIRD-PARTY-NOTICES.TXT"
    return path.read_text(encoding="utf-8-sig").strip()


def main():
    version = json.loads((UNITY / "package.json").read_text(encoding="utf-8"))["version"]
    with tempfile.TemporaryDirectory() as temp:
        out = Path(temp) / "out"
        subprocess.run(
            [
                "dotnet",
                "publish",
                "src/GGen",
                "--framework",
                "netstandard2.1",
                "--configuration",
                "Release",
                "--artifacts-path",
                str(Path(temp) / "artifacts"),
                "--output",
                str(out),
                "-p:RestoreLockedMode=true",
                f"-p:Version={version}",
                "-p:DebugType=none",
                "-p:ContinuousIntegrationBuild=true",
            ],
            cwd=CSHARP,
            check=True,
        )
        published = sorted(path.name for path in out.iterdir() if path.suffix in (".dll", ".xml"))
        if published != FILES:
            print(f"plugins: published {published}, expected {FILES}", file=sys.stderr)
            return 1
        for name in FILES:
            shutil.copyfile(out / name, PLUGINS / name)
        shutil.copyfile(ROOT / "LICENSE", UNITY / "LICENSE.md")
        assemblies = "\n".join(f"- `{name}`" for name in FILES if name.endswith(".dll") and name != "GGen.dll")
        (UNITY / "Third Party Notices.md").write_text(
            DOTNET_LICENSE.format(assemblies="\n" + assemblies, notices=notices(Path(temp))), encoding="utf-8"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
