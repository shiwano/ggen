import argparse
import hashlib
import io
import json
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

# ubuntu:noble-20261120.1
BASE = {
    "amd64": "index.docker.io/library/ubuntu@sha256:b7521181b30c566b297c6b60a0a59124213353c05552c67c76285ffef2866486",
    "arm64": "index.docker.io/library/ubuntu@sha256:0441d7a15b4d567b3e581c598cea45bd2f38cb2834c3b706550c8bebf075064f",
}
PLATFORM = {"amd64": "linux-x86_64", "arm64": "linux-arm64"}
FETCHED = Path("dist/fetched")
RUNNER = {"amd64": "ubuntu-24.04", "arm64": "ubuntu-24.04-arm"}
REPOSITORY = "ghcr.io/shiwano/ggen"
PREFIX = "opt/ggen"
PATH = "/opt/ggen/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
ENTRYPOINT = ["/opt/ggen/bin/ggen"]
CMD = ["serve", "--host", "0.0.0.0", "--port", "8080"]
WORKDIR = "/out"
GPU = {"docker": ["--gpus", "all"], "podman": ["--device", "nvidia.com/gpu=all"]}
BACKEND_ENV = {
    "cpu": {},
    "cuda": {
        "NVIDIA_VISIBLE_DEVICES": "all",
        "NVIDIA_DRIVER_CAPABILITIES": "compute,utility",
    },
}


def version():
    with open("Cargo.toml", "rb") as file:
        return tomllib.load(file)["package"]["version"]


def host_arch():
    machine = platform.machine().lower()
    return {"x86_64": "amd64", "aarch64": "arm64"}.get(machine, machine)


def archive_path(backend, arch):
    return Path("dist") / f"ggen-{PLATFORM[arch]}-{backend}.zip"


def image_path(backend, arch):
    return Path("dist") / f"ggen-{PLATFORM[arch]}-{backend}.image.tar"


def image_ref(backend, arch):
    return f"{REPOSITORY}:{version()}-{backend}-{arch}"


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def find_archive(backend, arch):
    placed = archive_path(backend, arch)
    if placed.exists():
        print(f"using {placed}, whichever commit it was built from", file=sys.stderr)
        return placed
    head = git("rev-parse", "HEAD")
    fetched = FETCHED / head / placed.name
    if not fetched.exists():
        FETCHED.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=FETCHED) as temp:
            archive = Path(temp) / placed.name
            fetch(archive, head, backend, arch)
            fetched.parent.mkdir(exist_ok=True)
            archive.replace(fetched)
    return fetched


def fetch(archive, head, backend, arch):
    tag = f"v{version()}"
    tagged = subprocess.run(
        ["git", "rev-parse", "-q", "--verify", f"{tag}^{{commit}}"],
        capture_output=True,
        text=True,
    ).stdout.strip()
    if tagged == head:
        subprocess.run(
            [
                "gh",
                "release",
                "download",
                tag,
                "--pattern",
                f"{archive.name}*",
                "--dir",
                str(archive.parent),
            ],
            check=True,
        )
    else:
        runs = json.loads(
            subprocess.check_output(
                [
                    "gh",
                    "run",
                    "list",
                    "--workflow",
                    "release.yml",
                    "--event",
                    "workflow_dispatch",
                    "--commit",
                    head,
                    "--status",
                    "success",
                    "--limit",
                    "1",
                    "--json",
                    "databaseId",
                ]
            )
        )
        if not runs:
            raise SystemExit(
                f"{archive_path(backend, arch)} is missing and no successful workflow_dispatch run of "
                f"release.yml is on {head}: run one, or put the archive in dist/"
            )
        subprocess.run(
            [
                "gh",
                "run",
                "download",
                str(runs[0]["databaseId"]),
                "--name",
                f"ggen-{RUNNER[arch]}-{backend}",
                "--dir",
                str(archive.parent),
            ],
            check=True,
        )
    expected = archive.with_suffix(".zip.sha256").read_text().split()[0]
    with archive.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
            raise SystemExit(f"{archive.name}: sha256 mismatch")


def tar_info(name, mode, size=0, directory=False):
    info = tarfile.TarInfo(name)
    info.type = tarfile.DIRTYPE if directory else tarfile.REGTYPE
    info.mode = mode
    info.size = size
    return info


def layer(archive, licenses, license_file, out):
    files = {}
    with zipfile.ZipFile(archive) as packed:
        for entry in packed.infolist():
            mode = 0o755 if entry.external_attr >> 16 & 0o111 else 0o644
            files[f"{PREFIX}/{entry.filename}"] = (mode, packed.read(entry))
    for file in licenses.rglob("*"):
        if file.is_file():
            files[f"{PREFIX}/licenses/{file.relative_to(licenses).as_posix()}"] = (
                0o644,
                file.read_bytes(),
            )
    files[f"{PREFIX}/LICENSE"] = (0o644, license_file.read_bytes())
    directories = {"models", "out"}
    for name in files:
        parts = name.split("/")[:-1]
        directories.update("/".join(parts[:i]) for i in range(1, len(parts) + 1))
    with tarfile.open(out, "w", format=tarfile.PAX_FORMAT) as tar:
        for name in sorted(directories | files.keys()):
            if name in files:
                mode, data = files[name]
                tar.addfile(tar_info(name, mode, len(data)), io.BytesIO(data))
            else:
                tar.addfile(
                    tar_info(
                        name,
                        0o777 if name in ("models", "out") else 0o755,
                        directory=True,
                    )
                )


def build(backend, arch):
    ref = image_ref(backend, arch)
    out = image_path(backend, arch)
    archive = find_archive(backend, arch)
    with tempfile.TemporaryDirectory() as temp:
        layer_tar = Path(temp) / "layer.tar"
        layer(archive, Path("licenses"), Path("LICENSE"), layer_tar)
        env = {"PATH": PATH, "GGEN_MODEL_DIR": "/models", **BACKEND_ENV[backend]}
        command = [
            "crane",
            "mutate",
            BASE[arch],
            "--append",
            str(layer_tar),
            "--entrypoint",
            ",".join(ENTRYPOINT),
            "--cmd",
            ",".join(CMD),
            "--workdir",
            WORKDIR,
            "--exposed-ports",
            "8080/tcp",
            "--label",
            "org.opencontainers.image.source=https://github.com/shiwano/ggen",
            "--label",
            f"org.opencontainers.image.version={version()}",
            "--tag",
            ref,
            "--output",
            str(out),
        ]
        for key, value in env.items():
            command += ["--env", f"{key}={value}"]
        subprocess.run(command, check=True)


def load(container, backend, arch):
    subprocess.run(
        [container, "load", "-i", str(image_path(backend, arch))], check=True
    )


def requirements(container, backend):
    lines = []
    if Path(container).name == "podman":
        lines += [
            "rootless podman needs newuidmap and newgidmap (the distro's uidmap package),",
            "ranges for the user in /etc/subuid and /etc/subgid, and a signature policy in",
            "~/.config/containers/policy.json or /etc/containers/policy.json.",
        ]
    if backend == "cuda":
        lines.append("The cuda image needs the NVIDIA Container Toolkit,")
        lines.append(
            "and a CDI spec that lists nvidia.com/gpu (nvidia-ctk cdi generate) in a directory"
            " of cdi_spec_dirs."
            if Path(container).name == "podman"
            else "set up for docker's --gpus."
        )
    return lines


def health(port, key):
    request = urllib.request.Request(f"http://127.0.0.1:{port}/v1/health")
    if key:
        request.add_header("Authorization", f"Bearer {key}")
    with urllib.request.urlopen(request, timeout=5) as res:
        return json.load(res)


def check(container, backend, arch):
    key = "image-check"
    gpu = GPU[Path(container).name] if backend == "cuda" else []
    name = subprocess.check_output(
        [
            container,
            "run",
            "-d",
            "-p",
            "127.0.0.1::8080",
            *gpu,
            "-e",
            f"GGEN_API_KEY={key}",
            image_ref(backend, arch),
        ],
        text=True,
    ).strip()
    try:
        mapped = subprocess.check_output([container, "port", name, "8080"], text=True)
        port = mapped.splitlines()[0].rsplit(":", 1)[1]
        deadline = time.monotonic() + 60
        while True:
            try:
                health(port, None)
                raise RuntimeError("the server answered without the API key")
            except urllib.error.HTTPError as error:
                if error.code != 401:
                    raise
                break
            except (urllib.error.URLError, ConnectionError):
                if time.monotonic() > deadline:
                    raise
                time.sleep(1)
        body = health(port, key)
        if (
            body["status"] != "ready"
            or body["version"] != version()
            or body["backend"] != backend
        ):
            raise RuntimeError(f"unexpected health: {body}")
        subprocess.run([container, "stop", "-t", "30", name], check=True)
        code = subprocess.check_output(
            [container, "inspect", "-f", "{{.State.ExitCode}}", name], text=True
        )
        if int(code) != 0:
            raise RuntimeError(f"server exited with {code.strip()} on SIGTERM")
    finally:
        subprocess.run([container, "logs", name])
        subprocess.run([container, "rm", "-f", name], stdout=subprocess.DEVNULL)


def clean(container):
    shutil.rmtree(FETCHED, ignore_errors=True)
    for backend in BACKEND_ENV:
        for arch in BASE:
            image_path(backend, arch).unlink(missing_ok=True)
            ref = image_ref(backend, arch)
            loaded = (
                subprocess.run(
                    [container, "image", "inspect", ref],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                ).returncode
                == 0
            )
            if loaded:
                subprocess.run([container, "rmi", ref], check=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=["build", "load", "check", "clean"])
    parser.add_argument("--backend", choices=sorted(BACKEND_ENV))
    parser.add_argument("--arch", choices=sorted(BASE), default=host_arch())
    parser.add_argument("--container", default="docker")
    args = parser.parse_args()
    if args.command == "clean":
        clean(args.container)
    elif args.backend is None:
        parser.error("--backend is required")
    elif args.command == "build":
        build(args.backend, args.arch)
    else:
        try:
            (load if args.command == "load" else check)(
                args.container, args.backend, args.arch
            )
        except (subprocess.CalledProcessError, FileNotFoundError) as error:
            print(
                "\n".join([str(error), *requirements(args.container, args.backend)]),
                file=sys.stderr,
            )
            sys.exit(1)


if __name__ == "__main__":
    main()
