from __future__ import annotations

import json
import os
import shutil
import subprocess
import tempfile
from collections.abc import Iterator, Mapping
from contextlib import contextmanager

from ggen import SERVER_VERSION, _binary

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
BINARY = os.environ.get("GGEN_BIN") or os.path.join(ROOT, "target/debug/ggen")
MEDIA = os.path.join(ROOT, "tests/conformance/media")


def temp(prefix: str) -> str:
    return tempfile.mkdtemp(prefix=f"ggen-{prefix}-")


def binary_dir() -> str:
    """A `binary_dir` whose cpu backend, and metal on Apple Silicon, link to the binary under test."""
    directory = temp("bin")
    platform = _binary.platform()
    for backend in ("cpu", "metal") if platform == "darwin-arm64" else ("cpu",):
        bin_dir = os.path.join(directory, SERVER_VERSION, f"{platform}-{backend}", "bin")
        os.makedirs(bin_dir)
        os.symlink(BINARY, os.path.join(bin_dir, "ggen.exe" if _binary.windows() else "ggen"))
    return directory


def remove(*dirs: str) -> None:
    for directory in dirs:
        shutil.rmtree(directory, ignore_errors=True)


@contextmanager
def serve(args: list[str], env: Mapping[str, str] | None = None) -> Iterator[int]:
    """Starts `ggen serve` with `args`; yields its port, then ends it."""
    with subprocess.Popen(
        [BINARY, "serve", "--exit-on-stdin-eof", *args],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        env={**os.environ, **(env or {})},
    ) as server:
        assert server.stdout is not None and server.stdin is not None
        try:
            yield json.loads(server.stdout.readline())["port"]
        finally:
            server.stdin.close()
            server.wait()
