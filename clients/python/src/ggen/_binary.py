from __future__ import annotations

import hashlib
import json
import math
import os
import platform as _platform
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.request
import uuid
import zipfile
from collections.abc import Callable, Iterator, Mapping, Sequence
from contextlib import contextmanager, suppress
from dataclasses import dataclass
from typing import Any, Literal, TypeVar

from ._child import STDERR_TAIL, child_environ, exit_error
from ._errors import GGenError
from ._version import SERVER_VERSION

RELEASES = "https://github.com/shiwano/ggen/releases/download"
MANIFEST = "manifest.json"
ARCHIVE_DIGEST = ".archive-sha256"
AUTO_ORDER = ("cuda", "rocm", "vulkan", "cpu")
BACKENDS = ("cpu", "cuda", "rocm", "vulkan", "metal")
CHUNK = 1 << 16
DOWNLOAD_INTERVAL = 0.25
IDLE_TIMEOUT = 60.0
ABANDONED = 60 * 60
SHA256 = re.compile(r"\A[0-9a-fA-F]{64}\Z")

Manifest = dict[str, Any]
Platform = Literal["linux-x86_64", "linux-arm64", "windows-x86_64", "darwin-arm64"]


@dataclass(frozen=True)
class Device:
    """A device of a backend, as `ggen devices` lists it. `memory_total` is in bytes."""

    backend: str
    index: int
    name: str
    memory_total: int | None


@dataclass(frozen=True)
class DownloadProgress:
    backend: str
    completed: int
    total: int


@dataclass(frozen=True)
class Resolved:
    path: str
    backend: str


OnDownload = Callable[[DownloadProgress], object]


class ManifestError(Exception):
    pass


class Stopped(Exception):
    """The caller gave up on the resolution."""


class HandlerFailure(Exception):
    """What `on_download` raised, which ends the resolution as it is."""

    def __init__(self, thrown: Exception) -> None:
        super().__init__(thrown)
        self.thrown = thrown


T = TypeVar("T")


def handler_errors(call: Callable[[], T]) -> T:
    """Returns `call()`, raising what `on_download` raised in place of its `HandlerFailure`."""
    try:
        return call()
    except HandlerFailure as failure:
        thrown = failure.thrown
    raise thrown


def platform() -> str:
    system = sys.platform
    os_name = (
        "linux"
        if system.startswith("linux")
        else "darwin"
        if system == "darwin"
        else "windows"
        if system in ("win32", "cygwin")
        else None
    )
    machine = _platform.machine().lower()
    arch = "x86_64" if machine in ("x86_64", "amd64", "x64") else "arm64" if machine in ("arm64", "aarch64") else None
    if os_name is None or arch is None:
        raise GGenError("BINARY_UNAVAILABLE", f"unsupported platform {system}-{_platform.machine()}")
    return f"{os_name}-{arch}"


def windows() -> bool:
    """Whether the binary is a Windows one, as also under Cygwin, whose files still have modes."""
    return sys.platform in ("win32", "cygwin")


def relay_backend() -> str:
    """A relay runs no engine; the binary is the platform's lightest."""
    return "metal" if platform() == "darwin-arm64" else "cpu"


def default_binary_dir() -> str:
    def env(name: str) -> str | None:
        return os.environ.get(name) or None

    return env("GGEN_BINARY_DIR") or os.path.join(
        env("XDG_CACHE_HOME") or os.path.join(os.path.expanduser("~"), ".cache"), "ggen", "bin"
    )


VERSION = re.compile(r"\A[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.+-]+)?\Z")


def prune_versions(root: str, version: str) -> None:
    """Removes the directories of the other versions in `root`, ignoring a failure to remove one."""
    try:
        entries = list(os.scandir(root))
    except OSError:
        return
    for e in entries:
        with suppress(OSError):
            if e.name != version and VERSION.match(e.name) and e.is_dir(follow_symlinks=False):
                shutil.rmtree(e.path, ignore_errors=True)


def remove_abandoned(binary_dir: str) -> None:
    """Removes the temporary directories of downloads to `binary_dir` that wrote nothing for an hour, ignoring
    a failure."""
    try:
        entries = list(os.scandir(binary_dir))
    except OSError:
        return
    for e in entries:
        with suppress(OSError):
            if not e.name.startswith(f".{platform()}-") or not e.is_dir(follow_symlinks=False):
                continue
            last = os.stat(e.path).st_mtime
            with suppress(OSError):
                last = max(last, os.stat(os.path.join(e.path, "archive.zip")).st_mtime)
            if time.time() - last > ABANDONED:
                shutil.rmtree(e.path, ignore_errors=True)


def executable(binary_dir: str, backend: str) -> str:
    return os.path.join(binary_dir, f"{platform()}-{backend}", "bin", "ggen.exe" if windows() else "ggen")


def check_stop(stop: threading.Event | None) -> None:
    if stop is not None and stop.is_set():
        raise Stopped


@contextmanager
def io_unavailable(binary_dir: str) -> Iterator[None]:
    """Turns a failure to read or write `binary_dir` into `BINARY_UNAVAILABLE`."""
    try:
        yield
    except OSError as e:
        raise GGenError("BINARY_UNAVAILABLE", f"{binary_dir}: {e}") from e


def resolve(
    *,
    binary_dir: str | None = None,
    prune_binaries: bool = True,
    backend: str | None = None,
    download: bool = True,
    on_download: OnDownload | None = None,
    releases: str | None = None,
    stop: threading.Event | None = None,
    idle_timeout: float = IDLE_TIMEOUT,
) -> Resolved:
    """Returns the `ggen` executable and its backend, downloading it unless `download` is false."""
    return handler_errors(
        lambda: _resolve(binary_dir, prune_binaries, backend, download, on_download, releases, stop, idle_timeout)
    )


def _resolve(
    binary_dir: str | None,
    prune_binaries: bool,
    backend: str | None,
    download: bool,
    on_download: OnDownload | None,
    releases: str | None,
    stop: threading.Event | None = None,
    idle_timeout: float = IDLE_TIMEOUT,
) -> Resolved:
    from ._resolver import Resolver

    return Resolver(
        binary_dir=binary_dir,
        prune_binaries=prune_binaries,
        download=download,
        on_download=on_download,
        releases=releases,
        stop=stop,
        idle_timeout=idle_timeout,
    ).resolve(backend)


def list_devices(
    *,
    binary_dir: str | None = None,
    prune_binaries: bool = True,
    download: bool = True,
    on_download: OnDownload | None = None,
    releases: str | None = None,
) -> list[Device]:
    """`ggen devices`, run by the first binary in `<binary_dir>/<version>` that runs, the fallback's first,
    else by `ggen-probe`, else, when the manifest has none for the platform,
    by the downloaded fallback: Metal on macOS arm64, CPU elsewhere."""
    root = binary_dir or default_binary_dir()
    binary_dir = os.path.join(root, SERVER_VERSION)

    def find() -> list[Device]:
        with io_unavailable(binary_dir):
            return _find_devices(root, binary_dir, prune_binaries, download, on_download, releases or RELEASES)

    return handler_errors(find)


def _find_devices(
    root: str, binary_dir: str, prune_binaries: bool, download: bool, on_download: OnDownload | None, releases: str
) -> list[Device]:
    version = SERVER_VERSION
    fallback = relay_backend()
    order = [fallback, *(b for b in BACKENDS if b != fallback)]
    installed = [b for b in order if os.path.exists(executable(binary_dir, b))]
    errors: list[Exception] = []
    for backend in installed:
        try:
            resolved = resolve(binary_dir=root, backend=backend, download=False, releases=releases)
            return devices(resolved.path)
        except Exception as e:
            errors.append(e)
    tried = list(installed)
    source: Manifest | None
    try:
        source = saved_manifest(binary_dir, version)
    except Exception:
        source = None
    if source is None and download:
        try:
            source = release_manifest(binary_dir, version, releases)
        except Exception:
            source = None
    probe = (source or {}).get("probes", {}).get(platform())
    if probe and (download or os.path.exists(probe_path(binary_dir, probe))):
        tried.append("ggen-probe")
        try:
            return probe_devices(ensure_probe(binary_dir, probe))
        except Exception as e:
            errors.append(e)
    if not probe and download and fallback not in installed:
        tried.append(fallback)
        try:
            resolved = _resolve(root, prune_binaries, fallback, True, on_download, releases)
            return devices(resolved.path)
        except HandlerFailure:
            raise
        except Exception as e:
            errors.append(e)
    if len(errors) == 1:
        raise errors[0]
    if not errors:
        raise GGenError("BINARY_UNAVAILABLE", f"no ggen binary for {platform()} in {binary_dir} and download is false")
    last = errors[-1]
    message = "; ".join(f"{name}: {error}" for name, error in zip(tried, errors, strict=False))
    raise GGenError(last.code if isinstance(last, GGenError) else "BINARY_UNAVAILABLE", message)


def _valid_entry(entry: Any) -> bool:
    return (
        isinstance(entry, dict)
        and isinstance(entry.get("sha256"), str)
        and SHA256.match(entry["sha256"]) is not None
        and isinstance(entry.get("url"), str)
        and re.match(r"\Ahttps?://", entry["url"]) is not None
        and isinstance(entry.get("size"), int | float)
        and not isinstance(entry.get("size"), bool)
        and entry["size"] > 0
    )


def parse_manifest(text: str, origin: str) -> Manifest:
    try:
        manifest = json.loads(text)
    except ValueError as e:
        raise ManifestError(f"{origin}: {e}") from e
    if not (
        isinstance(manifest, dict)
        and isinstance(manifest.get("version"), str)
        and isinstance(manifest.get("archives"), dict)
        and isinstance(manifest.get("probes", {}), dict)
    ):
        raise ManifestError(f"{origin}: not a manifest")
    for key, entry in {**manifest["archives"], **manifest.get("probes", {})}.items():
        if not _valid_entry(entry):
            raise ManifestError(f"{origin}: invalid entry {key}")
    return manifest


def readable(text: str) -> bool:
    try:
        parse_manifest(text, MANIFEST)
    except ManifestError:
        return False
    return True


def read_text(path: str) -> str | None:
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except (OSError, UnicodeDecodeError):
        return None


def saved_manifest(binary_dir: str, version: str) -> Manifest | None:
    """`<binary_dir>/manifest.json`, unless it is absent or unreadable; one of another version is refused."""
    path = os.path.join(binary_dir, MANIFEST)
    text = read_text(path)
    if text is None or not readable(text):
        return None
    manifest = parse_manifest(text, path)
    if manifest["version"] != version:
        raise GGenError(
            "BINARY_UNAVAILABLE",
            f"{binary_dir} holds the binaries of ggen {manifest['version']}, not {version}; use another binary_dir",
        )
    return manifest


def release_manifest(binary_dir: str, version: str, releases: str, stop: threading.Event | None = None) -> Manifest:
    """The manifest of the release of `version`, saved as `<binary_dir>/manifest.json` when none is there."""
    url = f"{releases}/v{version}/{MANIFEST}"
    try:
        body = bytearray()
        with http_get(url) as response:
            while chunk := response.read1(CHUNK):
                check_stop(stop)
                body += chunk
        check_stop(stop)
        text = body.decode("utf-8")
        manifest = parse_manifest(text, url)
        if manifest["version"] != version:
            raise ManifestError(f"version {manifest['version']}, expected {version}")
    except Stopped:
        raise
    except Exception as e:
        raise GGenError("BINARY_UNAVAILABLE", f"{url}: {e}") from e
    save(binary_dir, text)
    saved_manifest(binary_dir, version)
    return manifest


def save(binary_dir: str, text: str) -> None:
    """Writes `text` as `<binary_dir>/manifest.json` unless a readable one is there."""
    path = os.path.join(binary_dir, MANIFEST)
    current = read_text(path)
    if current is not None and readable(current):
        return
    os.makedirs(binary_dir, exist_ok=True)
    temp = os.path.join(binary_dir, f".{MANIFEST}.{uuid.uuid4()}")
    with open(temp, "w", encoding="utf-8", newline="") as f:
        f.write(text)
    os.replace(temp, path)


def check_version(binary: str, version: str) -> None:
    parts = run(binary, ["--version"]).split()
    actual = parts[-1] if parts else ""
    if actual != version:
        raise GGenError("BINARY_UNAVAILABLE", f"{binary} is ggen {actual}, not {version}; use another binary_dir")


def place_binaries(
    *,
    binary_dir: str,
    platform: str,
    backends: Sequence[str],
    runner_dir: str | None,
    runner_backend: str,
    releases: str | None,
) -> None:
    """`ggen bundle`, run by the binary of `runner_backend` in `runner_dir`, with the release manifest of this
    version."""
    args = ["bundle", "--binary-dir", binary_dir, "--platform", platform]
    for backend in backends:
        args += ["--backend", backend]
    args += ["--manifest", f"{releases or RELEASES}/v{SERVER_VERSION}/{MANIFEST}"]
    runner = resolve(binary_dir=runner_dir, backend=runner_backend, releases=releases)
    try:
        run(runner.path, args)
    except GGenError as e:
        if e.stderr is None:
            raise
        lines = [line for line in e.stderr.splitlines() if line.strip()]
        message = lines[-1].strip().removeprefix("Error: ") if lines else e.message
        raise GGenError("BINARY_UNAVAILABLE", message, stderr=e.stderr) from e


def run(binary: str, args: list[str], env: Mapping[str, str] | None = None) -> str:
    """Runs `binary` and gives its stdout, or raises the error it printed there."""
    command = " ".join([binary, *args])
    environ = {**child_environ(), **(env or {})}
    try:
        completed = subprocess.run([binary, *args], input=b"", capture_output=True, env=environ, check=False)
    except OSError as e:
        raise GGenError("PROCESS_EXITED", f"{command}: {e}") from e
    stdout = completed.stdout.decode("utf-8", "replace")
    if completed.returncode == 0:
        return stdout
    stderr = completed.stderr.decode("utf-8", "replace")[-STDERR_TAIL:]
    try:
        printed = json.loads(stdout)
    except ValueError:
        printed = None
    if isinstance(printed, dict) and isinstance(printed.get("error"), dict):
        raise GGenError.from_detail(printed["error"], stderr=stderr)
    raise exit_error(command, completed.returncode, stderr)


def devices(binary: str) -> list[Device]:
    return parse_devices(run(binary, ["devices"]))


def probe_devices(probe: str) -> list[Device]:
    return parse_devices(run(probe, []))


def parse_devices(text: str) -> list[Device]:
    try:
        return [
            Device(backend=d["backend"], index=d["index"], name=d["name"], memory_total=d.get("memoryTotal"))
            for d in json.loads(text)["devices"]
        ]
    except (ValueError, LookupError, TypeError, AttributeError) as e:
        raise GGenError("BINARY_UNAVAILABLE", f"the device list is not valid: {e!r}") from e


def probe_path(binary_dir: str, entry: Mapping[str, Any]) -> str:
    name = entry["sha256"].lower() + (".exe" if windows() else "")
    return os.path.join(binary_dir, f"{platform()}-probe", name)


def _make_executable(path: str) -> None:
    if sys.platform != "win32":
        os.chmod(path, 0o755)


def ensure_probe(binary_dir: str, entry: Mapping[str, Any], stop: threading.Event | None = None) -> str:
    """Downloads `ggen-probe` unless it is there."""
    path = probe_path(binary_dir, entry)
    if os.path.exists(path):
        return path
    directory = os.path.dirname(path)
    os.makedirs(directory, exist_ok=True)
    temp = os.path.join(directory, f".{uuid.uuid4()}")
    try:
        with unavailable(entry):
            fetch_archive(entry, temp, stop=stop)
        _make_executable(temp)
        try:
            os.rename(temp, path)
        except OSError:
            if not os.path.exists(path):
                raise
    finally:
        _remove(temp)
    return path


def install(
    source: Manifest,
    binary_dir: str,
    backend: str,
    on_download: OnDownload | None,
    stop: threading.Event | None = None,
    idle_timeout: float = IDLE_TIMEOUT,
) -> None:
    key = f"{platform()}-{backend}"
    entry = source["archives"].get(key)
    if entry is None:
        raise GGenError("BINARY_UNAVAILABLE", f"no archive for {key} in the manifest of {source['version']}")
    dest = os.path.join(binary_dir, key)
    os.makedirs(binary_dir, exist_ok=True)
    temp = tempfile.mkdtemp(prefix=f".{key}-", dir=binary_dir)
    try:
        archive = os.path.join(temp, "archive.zip")
        size = int(entry["size"])

        def progress(completed: int) -> None:
            if on_download is None:
                return
            try:
                on_download(DownloadProgress(backend=backend, completed=completed, total=size))
            except Exception as e:
                raise HandlerFailure(e) from None

        with unavailable(entry):
            fetch_archive(entry, archive, progress, stop=stop, idle_timeout=idle_timeout)
            extract(archive, os.path.join(temp, key))
        if not os.path.exists(executable(temp, backend)):
            raise GGenError("BINARY_UNAVAILABLE", f"{entry['url']}: no ggen executable in the archive")
        _make_executable(executable(temp, backend))
        with open(os.path.join(temp, key, ARCHIVE_DIGEST), "w", encoding="utf-8", newline="") as f:
            f.write(f"{entry['sha256']}\n")
        place(os.path.join(temp, key), dest, binary_dir, backend, entry)
    finally:
        shutil.rmtree(temp, ignore_errors=True)


def place(extracted: str, dest: str, binary_dir: str, backend: str, entry: Mapping[str, Any]) -> None:
    try:
        os.rename(extracted, dest)
        return
    except OSError as e:
        if not os.path.exists(executable(binary_dir, backend)):
            raise GGenError("BINARY_UNAVAILABLE", f"{dest} exists without the ggen executable; remove it ({e})") from e
    recorded = (read_text(os.path.join(dest, ARCHIVE_DIGEST)) or "").strip().lower()
    if recorded != entry["sha256"].lower():
        raise GGenError("BINARY_UNAVAILABLE", f"{dest} holds another archive than {entry['url']}; remove it")


@contextmanager
def unavailable(entry: Mapping[str, Any]) -> Iterator[None]:
    try:
        yield
    except (GGenError, Stopped, HandlerFailure):
        raise
    except Exception as e:
        raise GGenError("BINARY_UNAVAILABLE", f"{entry['url']}: {e}") from e


def fetch_archive(
    entry: Mapping[str, Any],
    path: str,
    progress: Callable[[int], None] | None = None,
    *,
    stop: threading.Event | None = None,
    idle_timeout: float = IDLE_TIMEOUT,
) -> None:
    digest = hashlib.sha256()
    completed = 0
    reported = -math.inf
    reported_bytes = 0
    with open(path, "wb") as file, http_get(entry["url"], idle_timeout) as response:
        while chunk := response.read1(CHUNK):
            check_stop(stop)
            digest.update(chunk)
            file.write(chunk)
            completed += len(chunk)
            now = time.monotonic()
            if progress is not None and now - reported >= DOWNLOAD_INTERVAL:
                reported = now
                reported_bytes = completed
                progress(completed)
        if progress is not None and reported_bytes != completed:
            progress(completed)
    check_stop(stop)
    actual = digest.hexdigest()
    if actual != entry["sha256"].lower():
        raise GGenError("BINARY_UNAVAILABLE", f"{entry['url']}: SHA-256 {actual} does not match {entry['sha256']}")


class HTTPStatusError(Exception):
    pass


@contextmanager
def http_get(url: str, idle_timeout: float = IDLE_TIMEOUT) -> Iterator[Any]:
    """The successful response of a GET, following redirects."""
    try:
        with urllib.request.urlopen(url, timeout=idle_timeout) as response:
            yield response
    except urllib.error.HTTPError as e:
        raise HTTPStatusError(f"HTTP {e.code}") from e


def extract(archive: str, dest: str) -> None:
    with zipfile.ZipFile(archive) as z:
        for info in z.infolist():
            # On Windows, `filename` is `orig_filename` with each `\` replaced by `/`.
            for name in (info.orig_filename, info.filename):
                parts = name.split("/")
                if "\\" in name or name.startswith("/") or any(p == ".." or ":" in p for p in parts):
                    raise ValueError(f"{archive}: unsafe entry {name}")
            target = os.path.join(dest, *[p for p in info.filename.split("/") if p])
            if info.is_dir():
                os.makedirs(target, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with z.open(info) as source, open(target, "wb") as out:
                shutil.copyfileobj(source, out, CHUNK)
            mode = (info.external_attr >> 16) & 0o777
            if mode and sys.platform != "win32":
                os.chmod(target, mode | stat.S_IRUSR | stat.S_IWUSR)


def _remove(path: str) -> None:
    with suppress(OSError):
        os.remove(path)
