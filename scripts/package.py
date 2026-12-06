import argparse
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import tempfile
import urllib.request
import zipfile
from pathlib import Path


def install_blas_kernels(library, directory, component):
    roots = [library.parent, library.parent.parent / "lib", library.parent.parent / "share"]
    for root in roots:
        kernels = root / component / "library"
        if kernels.is_dir():
            shutil.copytree(kernels, directory / component / "library", dirs_exist_ok=True)
            if component == "rocblas":
                for pack in (root.parent / ".kpack").glob("blas_lib_*.kpack"):
                    target = directory.parent / ".kpack" / pack.name
                    target.parent.mkdir(exist_ok=True)
                    shutil.copy2(pack, target)
            return
    raise FileNotFoundError(f"{component} kernel library for {library}")


LINUX_SYSTEM = {"libc.so.6", "libm.so.6", "libpthread.so.0", "libdl.so.2", "librt.so.1",
                "libgcc_s.so.1", "libstdc++.so.6", "libcuda.so.1", "libvulkan.so.1"}
WINDOWS_DRIVERS = {"nvcuda.dll", "vulkan-1.dll", "amdhip64_7.dll"}
VC_REDIST = re.compile(r"^(msvcp|vcruntime|vcomp|concrt|vccorlib|libomp)\d", re.I)


def install_linux(binary, libraries, directory):
    system = LINUX_SYSTEM
    sources = []
    pending = [binary, *libraries]
    while pending:
        obj = pending.pop()
        output = subprocess.check_output(["ldd", obj], text=True)
        for name, path in re.findall(r"^\s*(\S+) => (\S+)", output, re.MULTILINE):
            if name in system:
                continue
            target = directory / name
            if not target.exists():
                source = Path(path)
                if not source.is_file():
                    raise RuntimeError(f"{obj}: missing dependency {name}")
                shutil.copy2(source, target)
                sources.append(source)
                if name.startswith("libhsa-runtime64.so"):
                    dxg = next(source.parent.glob("librocdxg.so*"), None)
                    if dxg is not None:
                        plugin = directory / "librocdxg.so"
                        shutil.copy2(dxg, plugin)
                        pending.append(plugin)
                for component in ("rocblas", "hipblaslt"):
                    if name.startswith(f"lib{component}.so"):
                        install_blas_kernels(source, directory, component)
                pending.append(target)
        obj.chmod(obj.stat().st_mode | 0o200)
        rpath = "$ORIGIN/../lib" if obj == binary else "$ORIGIN"
        subprocess.run(["patchelf", "--set-rpath", rpath, obj], check=True)
    return sources


def install_macos(binary, libraries, directory):
    pending = [binary, *libraries]
    visited = set()
    while pending:
        obj = pending.pop()
        if obj in visited:
            continue
        visited.add(obj)
        deps = subprocess.check_output(["otool", "-L", obj], text=True).splitlines()[1:]
        if obj != binary:
            deps = deps[1:]
            subprocess.run(["install_name_tool", "-id", "@rpath/" + obj.name, obj], check=True)
        for line in deps:
            dep = line.strip().split(" (", 1)[0]
            if dep.startswith(("/usr/lib/", "/System/Library/")):
                continue
            name = Path(dep).name
            target = directory / name
            if not target.exists():
                options = [Path(dep), Path("/opt/homebrew/opt/libomp/lib") / name]
                source = next((f for f in options if f.is_file()), None)
                if source is None and name.startswith("libaudiocpp."):
                    source = next(f for f in libraries if f.name.startswith("libaudiocpp."))
                if source is None:
                    raise FileNotFoundError(dep)
                shutil.copy2(source, target)
                target.chmod(0o755)
                pending.append(target)
            prefix = "@executable_path/../lib/" if obj == binary else "@loader_path/"
            subprocess.run(["install_name_tool", "-change", dep, prefix + name, obj], check=True)
        subprocess.run(["codesign", "--force", "--sign", "-", obj], check=True)


def install_windows(binary, libraries, directory):
    sources = []
    pending = [binary, *libraries]
    visited = set()
    windows_dir = Path(os.environ["SystemRoot"]).resolve()
    while pending:
        obj = pending.pop()
        if obj in visited:
            continue
        visited.add(obj)
        deps = subprocess.check_output(["dumpbin", "/dependents", obj], text=True, errors="replace")
        for name in re.findall(r"^\s+([\w.+-]+\.dll)\s*$", deps, re.I | re.M):
            if name.lower().startswith(("api-ms-win-", "ext-ms-win-")):
                continue
            if name.lower() in WINDOWS_DRIVERS:
                continue
            target = directory / name
            if target.exists():
                continue
            source = shutil.which(name, mode=os.F_OK)
            if not source:
                raise FileNotFoundError(name)
            source = Path(source).resolve()
            if source.is_relative_to(windows_dir) and not VC_REDIST.match(name):
                continue
            shutil.copy2(source, target)
            sources.append(source)
            for component in ("rocblas", "hipblaslt"):
                if name.lower().startswith(component):
                    install_blas_kernels(source, directory, component)
            pending.append(target)
    return sources


def cuda_license(sources):
    if override := os.environ.get("CUDA_LICENSE"):
        return Path(override)
    roots = []
    for source in sources:
        root = source.resolve().parent.parent
        roots.extend([source.parent.parent, root])
        if root.parent.name == "targets":
            roots.append(root.parent.parent)
    if toolkit := os.environ.get("CUDA_PATH"):
        roots.append(Path(toolkit))
    for root in roots:
        for name in ("EULA.txt", "doc/EULA.txt", "LICENSE"):
            path = root / name
            if path.is_file():
                return path
    raise FileNotFoundError("Set CUDA_LICENSE to the EULA text file for the bundled CUDA Toolkit.")


def install_licenses(directory, sources):
    engines = Path("engines")
    audio = engines / "audio.cpp"
    image = engines / "stable-diffusion.cpp"
    documents = {
        "audio.cpp/LICENSE": audio / "LICENSE",
        "audio.cpp/ggml/LICENSE": audio / "external/ggml/LICENSE",
        "stable-diffusion.cpp/LICENSE": image / "LICENSE",
        "stable-diffusion.cpp/ggml/LICENSE": image / "ggml/LICENSE",
        "libvpx/LICENSE": Path("thirdparty/libvpx/LICENSE"),
        "libvpx/PATENTS": Path("thirdparty/libvpx/PATENTS"),
        "libwebm/LICENSE.TXT": Path("thirdparty/libwebm/LICENSE.TXT"),
        "libwebm/PATENTS.TXT": Path("thirdparty/libwebm/PATENTS.TXT"),
    }
    cuda = [source for source in sources if re.match(
        r"(?:lib(?:cublas(?:lt)?|cudart|cufft)\.so(?:\.|$)|(?:cublas(?:lt)?|cudart|cufft)64_\d+\.dll$)",
        source.name, re.IGNORECASE)]
    if cuda:
        documents["stable-diffusion.cpp/cutlass/LICENSE.txt"] = image / "thirdparty/cutlass/LICENSE.txt"
        documents["cuda/EULA.txt"] = cuda_license(cuda)
    if any(source.name.startswith("libgomp.so") for source in sources):
        gomp = Path(__file__).with_name("licenses") / "libgomp"
        for name in ("COPYING3", "COPYING.RUNTIME"):
            documents[f"libgomp/{name}"] = gomp / name
    bundled = Path(__file__).with_name("licenses")
    for library in ("libvorbis", "libogg"):
        documents[f"{library}/COPYING"] = bundled / library / "COPYING"
    for name, source in documents.items():
        dest = directory / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, dest)


def check_closure(root):
    root = root.resolve()
    problems = []
    if platform.system() == "Linux":
        env = {k: v for k, v in os.environ.items() if k != "LD_LIBRARY_PATH"}
        for obj in [root / "bin" / "ggen", *sorted((root / "lib").glob("*.so*"))]:
            output = subprocess.check_output(["ldd", obj], text=True, env=env)
            for name, path in re.findall(r"^\s*(\S+) => (.+?)(?: \(0x[0-9a-f]+\))?$", output, re.MULTILINE):
                if name in LINUX_SYSTEM or name.startswith("/"):
                    continue
                if path == "not found" or not Path(path).resolve().is_relative_to(root):
                    problems.append(f"{obj.name}: {name} => {path}")
    elif platform.system() == "Darwin":
        for obj in [root / "bin" / "ggen", *sorted((root / "lib").glob("*.dylib"))]:
            lines = subprocess.check_output(["otool", "-L", obj], text=True).splitlines()[1:]
            for line in lines:
                dep = line.strip().split(" (", 1)[0]
                if dep.startswith(("/usr/lib/", "/System/Library/")):
                    continue
                if not dep.startswith(("@rpath/", "@executable_path/", "@loader_path/")) or \
                        not (root / "lib" / Path(dep).name).is_file():
                    problems.append(f"{obj.name}: {dep}")
    elif os.name == "nt":
        bundled = {f.name.lower() for f in (root / "bin").iterdir()}
        system32 = Path(os.environ["SystemRoot"]) / "System32"
        for obj in sorted((root / "bin").glob("*.[de][lx][le]")):
            deps = subprocess.check_output(["dumpbin", "/dependents", obj], text=True, errors="replace")
            for name in re.findall(r"^\s+([\w.+-]+\.dll)\s*$", deps, re.I | re.M):
                lower = name.lower()
                if lower in bundled or lower in WINDOWS_DRIVERS or lower.startswith(("api-ms-win-", "ext-ms-win-")):
                    continue
                if VC_REDIST.match(lower) or not (system32 / name).is_file():
                    problems.append(f"{obj.name}: {name}")
    if problems:
        raise RuntimeError("dependencies outside the archive:\n" + "\n".join(dict.fromkeys(problems)))


def smoke(executable):
    check_closure(executable.parent.parent)
    devices = json.loads(subprocess.check_output([str(executable.resolve()), "devices"], timeout=60))["devices"]
    if not devices or devices[-1]["backend"] != "cpu":
        raise RuntimeError(f"unexpected devices: {devices}")
    with tempfile.TemporaryDirectory() as models:
        proc = subprocess.Popen([str(executable.resolve()), "serve", "--model-dir", models, "--backend", "cpu",
                                 "--exit-on-stdin-eof"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        assert proc.stdin is not None and proc.stdout is not None
        try:
            event = json.loads(proc.stdout.readline())
            with urllib.request.urlopen(f"http://127.0.0.1:{event['port']}/v1/health", timeout=15) as res:
                health = json.load(res)
            if health["status"] != "ready" or health["loaded"] is not None:
                raise RuntimeError(f"unexpected health: {health}")
        finally:
            proc.stdin.close()
            if code := proc.wait(timeout=30):
                raise RuntimeError(f"server exited with {code:#x}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--sd-library", type=Path, required=True)
    parser.add_argument("--audio-library", type=Path, required=True)
    parser.add_argument("--runtime", type=Path, action="append", default=[])
    parser.add_argument("--archive", type=Path, required=True)
    parser.add_argument("--skip-smoke", action="store_true")
    args = parser.parse_args()
    args.archive.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.archive.parent) as tmp:
        root = Path(tmp) / "ggen"
        bin_dir = root / "bin"
        lib_dir = bin_dir if os.name == "nt" else root / "lib"
        bin_dir.mkdir(parents=True)
        lib_dir.mkdir(exist_ok=True)
        binary = bin_dir / args.binary.name
        shutil.copy2(args.binary, binary)
        libraries = []
        sources = list(args.runtime)
        for source in [args.sd_library, args.audio_library, *args.runtime]:
            target = lib_dir / source.name
            shutil.copy2(source, target)
            libraries.append(target)
        if platform.system() == "Linux":
            for source in libraries.copy():
                soname = subprocess.check_output(["patchelf", "--print-soname", source], text=True).strip()
                if soname and soname != source.name:
                    source.rename(lib_dir / soname)
                    libraries[libraries.index(source)] = lib_dir / soname
            sources.extend(install_linux(binary, libraries, lib_dir))
        elif platform.system() == "Darwin":
            install_macos(binary, libraries, lib_dir)
        elif os.name == "nt":
            sources.extend(install_windows(binary, libraries, lib_dir))
        install_licenses(root / "licenses", sources)
        candidate = Path(tmp) / args.archive.name
        with zipfile.ZipFile(candidate, "w", zipfile.ZIP_DEFLATED, compresslevel=4) as archive:
            for file in sorted(root.rglob("*")):
                if file.is_file():
                    archive.write(file, file.relative_to(root))
        if not args.skip_smoke:
            extracted = Path(tmp) / "extracted"
            with zipfile.ZipFile(candidate) as archive:
                archive.extractall(extracted)
            installed = extracted / "bin" / binary.name
            installed.chmod(0o755)
            smoke(installed)
        with candidate.open("rb") as stream:
            checksum = hashlib.file_digest(stream, "sha256").hexdigest()
        digest_file = candidate.with_suffix(".zip.sha256")
        digest_file.write_text(f"{checksum}  {args.archive.name}\n")
        candidate.replace(args.archive)
        digest_file.replace(args.archive.with_suffix(".zip.sha256"))


if __name__ == "__main__":
    main()
