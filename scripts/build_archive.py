import argparse
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

from package import smoke


def platform_name():
    machine = platform.machine().lower()
    machine = {"amd64": "x86_64", "aarch64": "arm64"}.get(machine, machine)
    return f"{platform.system().lower()}-{machine}"


def verify():
    archives = sorted(Path("dist").glob("*.zip"))
    if not archives:
        raise FileNotFoundError("dist/*.zip")
    for archive in archives:
        verify_archive(archive)


def verify_archive(archive):
    with archive.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    assert archive.with_suffix(".zip.sha256").read_text().split()[0] == digest
    with tempfile.TemporaryDirectory() as temp:
        with zipfile.ZipFile(archive) as packed:
            packed.extractall(temp)
        server = Path(temp) / "bin" / ("ggen.exe" if os.name == "nt" else "ggen")
        server.chmod(0o755)
        smoke(server)


def build(cache_only=False, skip_smoke=False):
    backend = os.environ["BACKEND"]
    command = [
        "cargo",
        "build",
        "--release",
        "--locked",
        "--message-format=json-render-diagnostics",
    ]
    if backend != "cpu":
        command += ["--features", backend]
    engines = [
        (
            "stable-diffusion.cpp",
            "stable-diffusion",
            "--sd-library",
            "GGEN_PREBUILT_SD",
        ),
        ("audio.cpp", "audiocpp", "--audio-library", "GGEN_PREBUILT_AUDIO"),
        ("imaging.cpp", "imaging", "--imaging-library", "GGEN_PREBUILT_IMAGING"),
    ]
    cache_root = os.environ.get("GGEN_ENGINE_CACHE")
    env = os.environ.copy()
    if cache_root:
        for engine, _, _, variable in engines:
            cached = Path(cache_root, engine).resolve()
            if cached.is_dir():
                env[variable] = str(cached)
    messages = subprocess.check_output(command, text=True, env=env)
    records = [json.loads(line) for line in messages.splitlines()]
    (binary,) = [
        Path(r["executable"])
        for r in records
        if r.get("executable") and r["target"]["name"] == "ggen"
    ]
    (linked,) = [
        r["linked_paths"]
        for r in records
        if r["reason"] == "build-script-executed"
        and (Path(r["out_dir"]) / "sd.rs").is_file()
    ]
    search = [
        Path(p.split("=", 1)[1] if p.startswith("native=") else p) for p in linked
    ]
    windows = os.name == "nt"
    extension = "dll" if windows else ("dylib" if sys.platform == "darwin" else "so")
    prefix = "" if windows else "lib"
    command = [sys.executable, "scripts/package.py", "--binary", str(binary)]
    for engine, name, flag, variable in engines:
        build_dir = (
            Path(env[variable])
            if variable in env
            else next(
                p.parent for p in search if p.name == "bin" and p.parent.name == engine
            )
        )
        (lib,) = (build_dir / "bin").rglob(f"{prefix}{name}.{extension}")
        if cache_root and variable not in env:
            dest = Path(cache_root, engine, "bin")
            dest.mkdir(parents=True)
            versioned = {
                *lib.parent.glob(lib.name + "*"),
                *lib.parent.glob(f"{prefix}{name}.*.{extension}"),
            }
            for library in versioned:
                shutil.copy2(library, dest / library.name, follow_symlinks=False)
            if windows:
                (import_lib,) = build_dir.rglob(f"{name}.lib")
                shutil.copy2(import_lib, dest)
        command += [flag, str(lib)]
    if cache_only:
        return
    if windows and backend == "cuda":
        for pattern in ["cudart64_*.dll", "cublas64_*.dll", "cublasLt64_*.dll"]:
            (dll,) = (Path(os.environ["CUDA_PATH"]) / "bin").glob(pattern)
            command += ["--runtime", str(dll)]
    name = f"ggen-{platform_name()}-{backend}.zip"
    if skip_smoke:
        command += ["--skip-smoke"]
    subprocess.run(command + ["--archive", str(Path("dist") / name)], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(allow_abbrev=False)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--smoke", action="store_true")
    mode.add_argument("--cache-only", action="store_true")
    mode.add_argument("--skip-smoke", action="store_true")
    args = parser.parse_args()
    if args.smoke:
        verify()
    else:
        build(cache_only=args.cache_only, skip_smoke=args.skip_smoke)
