from __future__ import annotations

import asyncio
import hashlib
import http.server
import io
import json
import os
import re
import shlex
import sys
import threading
import time
import tomllib
import zipfile
from collections.abc import Awaitable, Callable, Iterator
from contextlib import contextmanager, suppress
from typing import Any

import pytest

import ggen
from ggen import _binary, _client, _resolver
from tests import support

with open(os.path.join(support.ROOT, "tests/conformance/binaries.json"), encoding="utf-8") as f:
    FIXTURES: dict[str, Any] = json.load(f)
PLATFORM = _binary.platform()
VERSION = ggen.SERVER_VERSION


def script(spec: dict[str, Any]) -> str:
    lines = ["#!/bin/sh"]
    if spec.get("probe"):
        lines.append("[ $# -eq 0 ] || exit 2")
    if "exit" in spec:
        lines.append(f"exit {spec['exit']}")
    devices = [{"backend": b, "index": 0, "name": b, "memoryTotal": 1} for b in spec.get("devices", [])]
    lines.append(f'[ "$1" = --version ] && {{ echo "ggen {spec.get("version", VERSION)}"; exit; }}')
    if "print" in spec:
        lines.append(f"echo {shlex.quote(spec['print'])}")
    elif "session" in spec:
        session = spec["session"]
        lines.append('[ "$1" = session ] || exit 2')
        lines += [f"printf '%s\\n' {shlex.quote(json.dumps(line, separators=(',', ':')))}" for line in session["start"]]
        for answer in session.get("reply", []):
            lines.append("read -r line")
            lines += [f"printf '%s\\n' {shlex.quote(json.dumps(line, separators=(',', ':')))}" for line in answer]
    else:
        lines.append(f"echo '{json.dumps({'devices': devices}, separators=(',', ':'))}'")
    return "\n".join(lines) + "\n"


def zip_archive(entries: list[tuple[str, str, int]]) -> bytes:
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data, mode in entries:
            info = zipfile.ZipInfo(name)
            info.filename = name
            info.external_attr = (0o100000 | mode) << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, data)
    return buffer.getvalue()


def archive_entry(path: str, file: Any) -> tuple[str, str, int]:
    if isinstance(file, str):
        return path, script(FIXTURES["binaries"][file]), 0o755
    if "text" in file:
        return path, file["text"], 0o644
    return path, os.urandom((file["random"] + 1) // 2).hex()[: file["random"]], 0o644


def build_files() -> dict[str, bytes]:
    files = {f"/binaries/{name}": script(spec).encode() for name, spec in FIXTURES["binaries"].items()}
    for name, archive in FIXTURES["archives"].items():
        entries = [archive_entry(path, file) for path, file in archive.items()]
        files[f"/archives/{name}.zip"] = zip_archive(entries)
    return files


FILES = build_files()


class Release:
    """The release server of the cases."""

    def __init__(self) -> None:
        self.manifest: dict[str, Any] = {"status": 404}
        self.requests: list[str] = []
        release = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self) -> None:
                release.requests.append(self.path)
                if self.path.startswith("/stalled/"):
                    self.stall(FILES[self.path.replace("/stalled/", "/archives/", 1)])
                    return
                status, body = release.respond(self.path)
                self.send_response(status)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def stall(self, body: bytes) -> None:
                self.send_response(200)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body[: len(body) // 2])
                with suppress(OSError):
                    self.connection.recv(1)

            def log_message(self, format: str, *args: Any) -> None:
                pass

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.base = f"http://127.0.0.1:{self.server.server_address[1]}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def respond(self, path: str) -> tuple[int, bytes]:
        if path == f"/v{VERSION}/manifest.json":
            return self.manifest["status"], self.manifest.get("body", b"")
        if m := re.fullmatch(r"/status/(\d+)", path):
            return int(m[1]), b""
        body = FILES.get(path)
        return (200, body) if body is not None else (404, b"")


@pytest.fixture(scope="module")
def release() -> Iterator[Release]:
    server = Release()
    yield server
    server.server.shutdown()


@pytest.fixture(scope="module")
def runner() -> Iterator[str]:
    directory = support.binary_dir()
    yield directory
    support.remove(directory)


def entry(release: Release, spec: Any, path: Callable[[str], str]) -> dict[str, Any]:
    if isinstance(spec, dict) and "status" in spec:
        return {"url": f"{release.base}/status/{spec['status']}", "sha256": "0" * 64, "size": 1}
    if isinstance(spec, dict) and "stalled" in spec:
        stalled = entry(release, spec["stalled"], path)
        return {**stalled, "url": f"{release.base}/stalled/{spec['stalled']}.zip"}
    name = spec if isinstance(spec, str) else spec["archive"]
    body = FILES[path(name)]
    sha256 = hashlib.sha256(body).hexdigest() if isinstance(spec, str) else spec["sha256"]
    return {"url": release.base + path(name), "sha256": sha256, "size": len(body)}


def manifest(release: Release, spec: dict[str, Any]) -> dict[str, Any]:
    archives = {
        f"{PLATFORM}-{backend}": entry(release, archive, lambda name: f"/archives/{name}.zip")
        for backend, archive in spec["archives"].items()
    }
    result: dict[str, Any] = {"version": spec.get("version", VERSION), "archives": archives}
    if spec.get("probe"):
        result["probes"] = {PLATFORM: entry(release, spec["probe"], lambda name: f"/binaries/{name}")}
    return result


def substitute(value: Any, binary_dir: str) -> Any:
    if isinstance(value, str):
        return value.replace("{platform}", PLATFORM).replace("{version}", VERSION).replace("{binaryDir}", binary_dir)
    if isinstance(value, list):
        return [substitute(v, binary_dir) for v in value]
    if isinstance(value, dict):
        return {substitute(k, binary_dir): substitute(v, binary_dir) for k, v in value.items()}
    return value


@contextmanager
def environment(env: dict[str, str | None]) -> Iterator[None]:
    saved = dict(os.environ)
    for name, value in env.items():
        if value is None:
            os.environ.pop(name, None)
        else:
            os.environ[name] = value
    try:
        yield
    finally:
        os.environ.clear()
        os.environ.update(saved)


def prepare(release: Release, step: dict[str, Any], binary_dir: str) -> None:
    if "release" in step:
        spec = step["release"]
        release.manifest = (
            {"status": spec["status"]}
            if "status" in spec
            else {"status": 200, "body": json.dumps(manifest(release, spec)).encode()}
        )
    if "save" in step:
        os.makedirs(os.path.join(binary_dir, VERSION), exist_ok=True)
        with open(os.path.join(binary_dir, VERSION, "manifest.json"), "w", encoding="utf-8") as f:
            json.dump(manifest(release, step["save"]), f)
    for path, text in step.get("write", {}).items():
        os.makedirs(os.path.dirname(os.path.join(binary_dir, path)), exist_ok=True)
        with open(os.path.join(binary_dir, path), "w", encoding="utf-8") as f:
            f.write(text)
    if "remove" in step:
        target = os.path.join(binary_dir, step["remove"])
        if os.path.isdir(target) and not os.path.islink(target):
            support.remove(target)
        elif os.path.lexists(target):
            os.remove(target)
    for path, seconds in step.get("age", {}).items():
        at = time.time() - seconds
        os.utime(os.path.join(binary_dir, path), (at, at))


def call(
    release: Release,
    step: dict[str, Any],
    binary_dir: str,
    runner: str,
    on_download: Callable[[ggen.DownloadProgress], None],
    sessions: list[ggen.GGen],
) -> Any:
    common: dict[str, Any] = {"binary_dir": binary_dir, "releases": release.base, "on_download": on_download}
    if "resolve" in step:
        resolve = step["resolve"]
        return _binary.resolve(
            **common,
            backend=resolve.get("backend"),
            download=resolve.get("download", True),
            prune_binaries=resolve.get("pruneBinaries", True),
            idle_timeout=resolve["idleTimeout"] / 1000 if "idleTimeout" in resolve else _binary.IDLE_TIMEOUT,
        )
    if "listDevices" in step:
        return _binary.list_devices(**common, download=step["listDevices"].get("download", True))
    if "open" in step:
        backend = step["open"]["backend"]
        _binary.resolve(**common, backend=backend)
        sessions.append(ggen.open(binary_dir=binary_dir, backend=backend))
        return None
    if "instances" in step:
        return ggen.instances(binary_dir=binary_dir)
    if "run" in step:
        spec = step["run"]
        return sessions[-1].run(spec["kind"], inputs=spec["inputs"], id=spec["id"])
    if "bundle" in step:
        spec = step["bundle"]
        models = support.temp("models")
        try:
            return _client._bundle(
                models=spec.get("models"),
                platform=spec.get("platform"),
                backends=spec.get("backends"),
                binary_dir=binary_dir if "backends" in spec else None,
                model_dir=models,
                hf_token=None,
                civitai_token=None,
                verify=spec.get("verify", False),
                on_progress=None,
                runner=_client._Runner(backend="cpu", binary_dir=runner, releases=release.base, engine="fake"),
            )
        finally:
            support.remove(models)
    if "defaultBinaryDir" in step:
        default = step["defaultBinaryDir"]
        with environment(default["env"]):
            return _binary.Resolved(path=_binary.default_binary_dir(), backend="")
    return None


def run_step(release: Release, step: dict[str, Any], binary_dir: str, runner: str, sessions: list[ggen.GGen]) -> None:
    prepare(release, step, binary_dir)
    release.requests.clear()
    reports: list[tuple[ggen.DownloadProgress, float]] = []
    thrown = ggen.GGenError("INTERNAL", "thrown by on_download")
    throws = step.get("resolve", step.get("listDevices", {})).get("throw", False)

    def on_download(progress: ggen.DownloadProgress) -> None:
        if throws:
            raise thrown
        reports.append((progress, time.perf_counter()))

    value: Any = None
    error: Exception | None = None
    try:
        value = call(release, step, binary_dir, runner, on_download, sessions)
    except Exception as e:
        error = e
    expect = step.get("expect", {})
    if expect.get("thrown"):
        assert error is thrown, error
    elif "error" in expect:
        assert isinstance(error, ggen.GGenError), error
        assert error.code == expect["error"]["code"]
        if "message" in expect["error"]:
            assert re.search(expect["error"]["message"], error.message), error.message
    elif error is not None:
        raise error
    if "backend" in expect:
        assert value.backend == expect["backend"]
    if "path" in expect:
        assert os.path.abspath(value.path) == os.path.abspath(expect["path"])
        if "resolve" in step and not _binary.windows():
            assert os.access(value.path, os.X_OK)
    if "devices" in expect:
        assert value == [ggen.Device(backend=b, index=0, name=b, memory_total=1) for b in expect["devices"]]
    for path, text in expect.get("files", {}).items():
        with open(os.path.join(binary_dir, path), encoding="utf-8") as f:
            assert f.read() == text, path
    if "downloaded" in expect:
        size = len(FILES[f"/archives/{expect['downloaded']}.zip"])
        assert reports, "no download progress"
        assert (reports[-1][0].completed, reports[-1][0].total) == (size, size)
    if expect.get("throttled"):
        assert reports and reports[0][0].completed < reports[0][0].total, "the first report precedes the end"
        for i in range(1, len(reports) - 1):
            gap = (reports[i][1] - reports[i - 1][1]) * 1000
            assert gap >= 250, f"report {i} came {gap} ms after the one before"
    if "requests" in expect:
        assert release.requests == expect["requests"]
    for path, entries in expect.get("entries", {}).items():
        directory = os.path.join(binary_dir, path)
        assert sorted(os.listdir(directory) if os.path.isdir(directory) else []) == sorted(entries), path
    if "saved" in expect:
        with open(os.path.join(binary_dir, VERSION, "manifest.json"), encoding="utf-8") as f:
            assert json.load(f) == manifest(release, expect["saved"])


CASES: list[dict[str, Any]] = FIXTURES["cases"]


@pytest.mark.parametrize("case", CASES, ids=[c["name"] for c in CASES])
def test_case(release: Release, runner: str, case: dict[str, Any]) -> None:
    if any(PLATFORM.startswith(prefix) for prefix in case.get("skip", [])):
        pytest.skip(f"not on {PLATFORM}")
    directory = support.temp("binaries")
    release.manifest = {"status": 404}
    sessions: list[ggen.GGen] = []
    try:
        for step in case["steps"]:
            run_step(release, substitute(step, directory), directory, runner, sessions)
    finally:
        for session in reversed(sessions):
            session.close()
        support.remove(directory)


def test_an_entry_with_a_backslash_is_refused_where_zipfile_replaces_it(monkeypatch: pytest.MonkeyPatch) -> None:
    directory = support.temp("backslash")
    archive = os.path.join(directory, "archive.zip")
    try:
        with open(archive, "wb") as f:
            f.write(zip_archive([("bin\\ggen", "x", 0o644)]))
        monkeypatch.setattr(os, "sep", "\\")
        with pytest.raises(ValueError, match="unsafe entry"):
            _binary.extract(archive, os.path.join(directory, "out"))
    finally:
        monkeypatch.undo()
        support.remove(directory)


def test_a_probe_whose_path_has_a_space_runs_without_arguments() -> None:
    directory = support.temp("with space")
    probe = os.path.join(directory, "a probe")
    try:
        with open(probe, "w", encoding="utf-8") as f:
            f.write(script({"devices": ["cpu"], "probe": True}))
        os.chmod(probe, 0o755)
        assert [d.backend for d in _binary.probe_devices(probe)] == ["cpu"]
    finally:
        support.remove(directory)


def test_a_saved_manifest_with_invalid_utf8_is_unreadable() -> None:
    directory = support.temp("manifest")
    try:
        entry = b'{"url":"http://a/\xff","sha256":"' + b"0" * 64 + b'","size":1}'
        with open(os.path.join(directory, "manifest.json"), "wb") as f:
            f.write(b'{"version":"' + VERSION.encode() + b'","archives":{"x":' + entry + b"}}")
        assert _binary.saved_manifest(directory, VERSION) is None
    finally:
        support.remove(directory)


def test_the_package_runs_the_server_of_this_tree_and_shares_its_major_and_minor() -> None:
    with open(os.path.join(support.ROOT, "Cargo.toml"), "rb") as f:
        assert tomllib.load(f)["package"]["version"] == VERSION
    major, minor, patch = (int(p) for p in ggen.__version__.split("."))
    server_major, server_minor, server_patch = (int(p) for p in VERSION.split("."))
    assert (major, minor) == (server_major, server_minor)
    assert patch >= server_patch


def test_a_stop_ends_the_download_with_stopped() -> None:
    stop = threading.Event()

    class Stalled(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            stop.set()
            self.send_response(200)
            self.send_header("Content-Length", "100000000")
            self.end_headers()
            self.wfile.write(b"{")
            self.wfile.flush()
            threading.Event().wait(30)

        def log_message(self, format: str, *args: Any) -> None:
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Stalled)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    directory = support.temp("stalled")
    try:
        base = f"http://127.0.0.1:{server.server_address[1]}"
        archive = {"url": f"{base}/archive.zip", "sha256": "0" * 64, "size": 100000000}
        source = {"version": VERSION, "archives": {f"{PLATFORM}-cpu": archive}}
        with pytest.raises(_binary.Stopped):
            _binary.install(source, directory, "cpu", None, stop)
        assert os.listdir(directory) == []
    finally:
        server.shutdown()
        support.remove(directory)


def test_a_bundle_that_fails_without_stderr_is_binary_unavailable() -> None:
    runner = support.temp("silent")
    out = support.temp("bundle")
    try:
        bin_dir = os.path.join(runner, VERSION, f"{PLATFORM}-cpu", "bin")
        os.makedirs(bin_dir)
        path = os.path.join(bin_dir, "ggen")
        with open(path, "w", encoding="utf-8") as f:
            f.write(f'#!/bin/sh\n[ "$1" = --version ] && {{ echo "ggen {VERSION}"; exit; }}\nexit 1\n')
        os.chmod(path, 0o755)
        with pytest.raises(ggen.GGenError) as raised:
            _binary.place_binaries(
                binary_dir=out,
                platform=PLATFORM,
                backends=["cpu"],
                runner_dir=runner,
                runner_backend="cpu",
                releases="http://127.0.0.1:1",
            )
        assert raised.value.code == "BINARY_UNAVAILABLE"
        assert raised.value.message.endswith("exited with 1")
        assert raised.value.stderr == ""
    finally:
        support.remove(runner, out)


@pytest.mark.skipif(sys.platform == "win32" or PLATFORM == "darwin-arm64", reason="shell script binaries")
@pytest.mark.parametrize("backend", ["cpu", "auto"])
def test_what_on_download_raises_reaches_the_async_caller(
    release: Release, monkeypatch: pytest.MonkeyPatch, backend: str
) -> None:
    body = json.dumps(manifest(release, {"archives": {"cpu": "cpu", "cuda": "cuda-cpu"}})).encode()
    release.manifest = {"status": 200, "body": body}
    release.requests.clear()
    monkeypatch.setattr(_resolver, "RELEASES", release.base)
    thrown = LookupError("stop")
    threads: list[threading.Thread] = []

    def on_download(progress: ggen.DownloadProgress) -> None:
        threads.append(threading.current_thread())
        raise thrown

    directory = support.temp("download")
    try:
        with pytest.raises(LookupError) as raised:
            asyncio.run(_opened(ggen.open_async(binary_dir=directory, backend=backend, on_download=on_download)))
        assert raised.value is thrown
        assert threads == [threading.current_thread()]
        assert release.requests == [f"/v{VERSION}/manifest.json", "/archives/cpu.zip"]
    finally:
        release.manifest = {"status": 404}
        support.remove(directory)


@pytest.mark.skipif(sys.platform == "win32" or PLATFORM == "darwin-arm64", reason="shell script binaries")
def test_an_opening_is_awaited_again_after_on_download_raised(
    release: Release, monkeypatch: pytest.MonkeyPatch
) -> None:
    body = json.dumps(manifest(release, {"archives": {"cpu": "cpu"}})).encode()
    release.manifest = {"status": 200, "body": body}
    monkeypatch.setattr(_resolver, "RELEASES", release.base)

    def on_download(progress: ggen.DownloadProgress) -> None:
        raise StopIteration

    directory = support.temp("download")

    async def run() -> None:
        opening = ggen.open_async(binary_dir=directory, backend="cpu", on_download=on_download)
        for _ in range(2):
            with pytest.raises(RuntimeError) as raised:
                await asyncio.wait_for(_opened(opening), 10)
            assert isinstance(raised.value.__cause__, StopIteration)

    try:
        asyncio.run(run())
    finally:
        release.manifest = {"status": 404}
        support.remove(directory)


async def _opened(opening: Awaitable[ggen.AsyncGGen]) -> None:
    await (await opening).close()


@pytest.mark.skipif(sys.platform == "win32" or PLATFORM == "darwin-arm64", reason="shell script binaries")
def test_what_on_download_raises_keeps_its_context(release: Release) -> None:
    body = json.dumps(manifest(release, {"archives": {"cpu": "cpu"}})).encode()
    release.manifest = {"status": 200, "body": body}
    thrown = LookupError("stop")
    origin = KeyError("origin")

    def on_download(progress: ggen.DownloadProgress) -> None:
        try:
            raise origin
        except KeyError:
            raise thrown  # noqa: B904

    directory = support.temp("download")
    try:
        calls: list[Callable[[], object]] = [
            lambda: _binary.resolve(
                binary_dir=directory, backend="cpu", on_download=on_download, releases=release.base
            ),
            lambda: _binary.resolve(
                binary_dir=directory, backend="auto", on_download=on_download, releases=release.base
            ),
            lambda: _binary.list_devices(binary_dir=directory, on_download=on_download, releases=release.base),
        ]
        for call in calls:
            with pytest.raises(LookupError) as raised:
                call()
            assert raised.value is thrown
            assert thrown.__context__ is origin and not thrown.__suppress_context__
    finally:
        release.manifest = {"status": 404}
        support.remove(directory)
