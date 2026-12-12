import argparse
import platform
import shutil
import subprocess
import sys
from pathlib import Path

from vendor import copy_plugin, vendor

HOSTS = {
    "Windows": ("Win64", "RunUAT.bat"),
    "Darwin": ("Mac", "RunUAT.sh"),
    "Linux": ("Linux", "RunUAT.sh"),
}


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Build the plugin with an installed Unreal Engine"
    )
    parser.add_argument(
        "--engine",
        type=Path,
        required=True,
        help="the engine's directory, such as UE_5.6",
    )
    parser.add_argument(
        "--out", type=Path, required=True, help="where to write GGen/ and package/"
    )
    args = parser.parse_args()
    target, uat = HOSTS[platform.system()]
    runuat = args.engine / "Engine/Build/BatchFiles" / uat
    if not runuat.is_file():
        parser.error(f"{runuat} is missing")

    vendor()
    out = args.out.resolve()
    plugin = out / "GGen"
    package = out / "package"
    copy_plugin(plugin)
    if package.exists():
        shutil.rmtree(package)

    command = [
        str(runuat),
        "BuildPlugin",
        f"-Plugin={plugin / 'GGen.uplugin'}",
        f"-Package={package}",
        f"-TargetPlatforms={target}",
    ]
    return subprocess.run(command).returncode


if __name__ == "__main__":
    sys.exit(main())
