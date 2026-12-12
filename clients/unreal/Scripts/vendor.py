import argparse
import json
import shutil
import sys
import zipfile
from pathlib import Path

UNREAL = Path(__file__).resolve().parent.parent
ROOT = UNREAL.parent.parent
CPP = UNREAL.parent / "cpp"
VENDORED = UNREAL / "Source/ThirdParty/ggen"
PLUGIN_FILES = ["GGen.uplugin", "README.md", "LICENSE", "Source"]


def vendor() -> None:
    if VENDORED.exists():
        shutil.rmtree(VENDORED)
    for directory in ["include", "src", "third_party"]:
        shutil.copytree(CPP / directory, VENDORED / directory)
    shutil.copyfile(ROOT / "LICENSE", UNREAL / "LICENSE")


def copy_plugin(dest: Path) -> None:
    dest = dest.resolve()
    if dest.is_relative_to(UNREAL) or UNREAL.is_relative_to(dest):
        raise SystemExit(f"{dest} overlaps {UNREAL}")
    if dest.exists():
        shutil.rmtree(dest)
    dest.mkdir(parents=True)
    for name in PLUGIN_FILES:
        source = UNREAL / name
        if source.is_dir():
            shutil.copytree(source, dest / name)
        else:
            shutil.copyfile(source, dest / name)


def archive(path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as zip:
        for name in PLUGIN_FILES:
            source = UNREAL / name
            files = (
                sorted(p for p in source.rglob("*") if p.is_file())
                if source.is_dir()
                else [source]
            )
            for file in files:
                zip.write(file, Path("GGen") / file.relative_to(UNREAL))


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Copy the C++ client into Source/ThirdParty/ggen"
    )
    parser.add_argument(
        "--zip", type=Path, help="also write the plugin as GGen/ in this zip"
    )
    args = parser.parse_args()
    vendor()
    if args.zip:
        version = json.loads((UNREAL / "GGen.uplugin").read_text(encoding="utf-8"))[
            "VersionName"
        ]
        archive(args.zip)
        print(f"{args.zip}: GGen {version}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
