from __future__ import annotations

import hashlib
import os
import re
import shutil
import tempfile
from typing import Any

import ggen
from ggen import SERVER_VERSION, _binary

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
BINARY = os.environ.get("GGEN_BIN") or os.path.join(ROOT, "target/debug/ggen")
FAKE_PROVIDER = os.path.join(
    ROOT, "target/debug", "ggen-fake-provider.exe" if _binary.windows() else "ggen-fake-provider"
)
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


def snake(key: str) -> str:
    return re.sub(r"([A-Z])", lambda m: "_" + m[1].lower(), key)


def attribute(actual: Any, key: str) -> Any:
    if isinstance(actual, dict):
        return actual[key]
    return getattr(actual, snake(key))


def contains(actual: Any, expected: Any, path: str) -> None:
    """Whether `actual` matches `expected` as conformance cases define it."""
    if isinstance(expected, dict):
        if expected.get("$type") == "integer":
            assert isinstance(actual, int), path
            return
        if expected.get("$type") == "number":
            assert isinstance(actual, int | float) and not isinstance(actual, bool), path
            return
        if isinstance(expected.get("$suffix"), list):
            suffix = expected["$suffix"]
            assert isinstance(actual, list), f"{path}: not a list"
            assert actual[-len(suffix) :] == suffix, path
            return
        assert actual is not None, path
        for key, value in expected.items():
            contains(attribute(actual, key), value, f"{path}.{key}")
        return
    assert actual == expected, path


TYPES = {
    ggen.Images: "images",
    ggen.Image: "image",
    ggen.Audio: "audio",
    ggen.Video: "video",
    ggen.Transcript: "transcript",
    ggen.Beats: "beats",
    ggen.Raster: "raster",
    ggen.Intrinsics: "intrinsics",
    ggen.Embedding: "embedding",
    ggen.Detections: "detections",
    ggen.Shots: "shots",
    ggen.Tracks: "tracks",
    ggen.Poses: "poses",
    ggen.Faces: "faces",
    ggen.Caption: "caption",
    ggen.Classes: "classes",
    ggen.Trajectories: "trajectories",
    ggen.Cameras: "cameras",
}


def files(output: Any) -> list[ggen.Output]:
    return list(output.items) if isinstance(output, ggen.Images) else [output]


def check_outputs(result: ggen.Result, expected: dict[str, Any]) -> None:
    """Whether `result` holds exactly the outputs `expected`, each of whose files is whole."""
    assert sorted(result) == sorted(expected)
    for name, metadata in expected.items():
        output = result[name]
        assert TYPES[type(output)] == metadata["type"], f"{name}: type"
        contains(output, {k: v for k, v in metadata.items() if k != "type"}, name)
        for file in files(output):
            with open(file.file, "rb") as f:
                data = f.read()
            assert len(data) == file.size, f"{file.name}: size"
            assert hashlib.sha256(data).hexdigest() == file.sha256, f"{file.name}: sha256"
