import argparse
import json
import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path

from vendor import UNREAL, copy_plugin, vendor

HOSTS = {
    "Windows": ("Win64", "Build.bat", "Win64/UnrealEditor-Cmd.exe"),
    "Darwin": (
        "Mac",
        "Mac/Build.sh",
        "Mac/UnrealEditor.app/Contents/MacOS/UnrealEditor",
    ),
    "Linux": ("Linux", "Linux/Build.sh", "Linux/UnrealEditor"),
}


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Run the plugin's automation tests in an installed Unreal Engine's editor"
    )
    parser.add_argument(
        "--engine",
        type=Path,
        required=True,
        help="the engine's directory, such as UE_5.6",
    )
    parser.add_argument(
        "--out",
        type=Path,
        required=True,
        help="where to write Host/, the tests' files and report/",
    )
    parser.add_argument(
        "--filter", default="GGen.", help="the tests to run, by a part of their names"
    )
    args = parser.parse_args()
    target, build, editor = HOSTS[platform.system()]
    build = args.engine / "Engine/Build/BatchFiles" / build
    editor = args.engine / "Engine/Binaries" / editor
    for path in [build, editor]:
        if not path.is_file():
            parser.error(f"{path} is missing")

    vendor()
    out = args.out.resolve()
    host = out / "Host"
    copy_plugin(host / "Plugins/GGen")
    shutil.copytree(UNREAL / "Tests/Host", host, dirs_exist_ok=True)
    project = host / "GGenHost.uproject"
    report = out / "report"
    if report.exists():
        shutil.rmtree(report)

    built = subprocess.run(
        [
            str(build),
            "GGenHostEditor",
            target,
            "Development",
            f"-Project={project}",
            "-WaitMutex",
        ]
    )
    if built.returncode != 0:
        return built.returncode

    env = dict(os.environ, GGEN_TEST_DIR=str(out / "data"))
    ran = subprocess.run(
        [
            str(editor),
            str(project),
            f"-ExecCmds=Automation RunTests {args.filter}; Quit",
            "-TestExit=Automation Test Queue Empty",
            f"-ReportExportPath={report}",
            "-unattended",
            "-nullrhi",
            "-nosplash",
            "-nosound",
            "-stdout",
            "-FullStdOutLogOutput",
        ],
        env=env,
    )

    index = report / "index.json"
    if not index.is_file():
        print(f"{index} is missing", file=sys.stderr)
        return 1
    results = json.loads(index.read_text(encoding="utf-8-sig"))
    for test in results["tests"]:
        if test["state"] != "Success":
            print(f"{test['state']}: {test['fullTestPath']}", file=sys.stderr)
            for entry in test["entries"]:
                event = entry["event"]
                if event["type"] == "Error":
                    print(f"  {event['message']}", file=sys.stderr)
    succeeded = results["succeeded"] + results["succeededWithWarnings"]
    print(f"{succeeded} succeeded, {results['failed']} failed, {results['notRun']} not run")
    if ran.returncode != 0:
        print(f"the editor exited with {ran.returncode}", file=sys.stderr)
        return 1
    return 0 if results["failed"] == 0 and results["notRun"] == 0 and succeeded > 0 else 1


if __name__ == "__main__":
    sys.exit(main())
