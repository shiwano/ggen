from __future__ import annotations

import asyncio
import dataclasses
import errno
import functools
import json
import os
import re
import shutil
import threading
import uuid
from collections.abc import Callable, Iterator, Mapping
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any, BinaryIO, Generic, TypeVar, get_args, get_origin, get_type_hints

if TYPE_CHECKING:
    from _typeshed import DataclassInstance

    from ._kinds import Image


@dataclass(frozen=True)
class _Moved:
    path: str
    dev: int
    ino: int


class Moves:
    """Where `save` moved each session file, and the file's identity there."""

    def __init__(self) -> None:
        self._lock = threading.Lock()
        self._moves: dict[str, _Moved] = {}

    def get(self, origin: str) -> _Moved | None:
        with self._lock:
            return self._moves.get(origin)

    def set(self, origin: str, moved: _Moved) -> None:
        with self._lock:
            self._moves[origin] = moved


def _cross_device(error: OSError) -> bool:
    return error.errno == errno.EXDEV or getattr(error, "winerror", None) == 17


class Output:
    """An output file. It is removed after `output_ttl` or at `close` unless saved."""

    def __init__(self, output: Mapping[str, Any], moves: Moves) -> None:
        self.name: str = output["name"]
        self.media_type: str = output["mediaType"]
        self.size: int = output["size"]
        self.sha256: str = output["sha256"]
        self._origin: str = output["file"]
        self._moves = moves

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {self.name} {self.media_type} {self.file}>"

    @property
    def file(self) -> str:
        """The absolute path of the file."""
        moved = self._moves.get(self._origin)
        if moved is None:
            return self._origin
        try:
            now = os.stat(moved.path)
        except OSError:
            return moved.path
        if (now.st_dev, now.st_ino) != (moved.dev, moved.ino):
            raise OSError(f"{moved.path} no longer holds {self.name}; it was overwritten")
        return moved.path

    def read(self) -> bytes:
        """The bytes of the file."""
        with open(self.file, "rb") as f:
            return f.read()

    async def read_async(self) -> bytes:
        return await asyncio.to_thread(self.read)

    def open(self) -> BinaryIO:
        """Opens the file for reading."""
        return open(self.file, "rb")

    def save(self, path: str | os.PathLike[str]) -> str:
        """Moves the file to `path` and returns its absolute path; `file` is that path afterwards,
        also in a resubmitted job's result."""
        target = os.path.abspath(os.fspath(path))
        os.makedirs(os.path.dirname(target), exist_ok=True)
        source = self.file
        identity = os.stat(source)
        try:
            os.replace(source, target)
        except OSError as e:
            if not _cross_device(e):
                raise
            copy = f"{target}.{uuid.uuid4()}.tmp"
            try:
                shutil.copyfile(source, copy)
                identity = os.stat(copy)
                os.replace(copy, target)
            finally:
                if os.path.exists(copy):
                    os.remove(copy)
            os.remove(source)
        self._moves.set(self._origin, _Moved(target, identity.st_dev, identity.st_ino))
        return target

    async def save_async(self, path: str | os.PathLike[str]) -> str:
        return await asyncio.to_thread(self.save, path)


C = TypeVar("C", bound="DataclassInstance")


class JsonOutput(Output, Generic[C]):
    """An output file of JSON that holds a `C`."""

    _content: type[C]

    def parse(self) -> C:
        """What the file holds."""
        with open(self.file, encoding="utf-8") as f:
            return from_json(self._content, json.load(f))

    async def parse_async(self) -> C:
        return await asyncio.to_thread(self.parse)


def from_json(cls: type[C], value: Mapping[str, Any]) -> C:
    """The dataclass `cls`, whose fields are the keys of `value` in snake case. A field with a default may be absent."""
    held = {}
    for name, (key, required, read) in _fields(cls).items():
        if required or key in value:
            held[name] = read(value[key]) if read else value[key]
    return cls(**held)


Read = Callable[[Any], Any]


@functools.cache
def _fields(cls: Any) -> dict[str, tuple[str, bool, Read | None]]:
    """The key of each field, whether it is required, and what reads its value unless it is kept as it is."""
    hints = get_type_hints(cls)
    return {
        field.name: (
            re.sub(r"_([a-z])", lambda m: m[1].upper(), field.name),
            field.default is dataclasses.MISSING,
            _reader(hints[field.name]),
        )
        for field in dataclasses.fields(cls)
    }


def _reader(hint: Any) -> Read | None:
    if isinstance(hint, type) and dataclasses.is_dataclass(hint):
        return functools.partial(from_json, hint)
    read = next(filter(None, map(_reader, get_args(hint))), None)
    if read is None:
        return None
    if get_origin(hint) is list:
        return lambda value: [read(item) for item in value]
    return lambda value: None if value is None else read(value)


class Images:
    """Frames, each an `Image` in `items`."""

    def __init__(self, output: Mapping[str, Any], moves: Moves) -> None:
        from ._kinds import Image

        self.name: str = output["name"]
        self.media_type: str = output["mediaType"]
        self.count: int = output["count"]
        self.width: int = output["width"]
        self.height: int = output["height"]
        self.fps: float | None = output.get("fps")
        self.items: list[Image] = [
            Image(
                {
                    **item,
                    "name": f"{self.name}/{index}",
                    "mediaType": self.media_type,
                    "width": self.width,
                    "height": self.height,
                },
                moves,
            )
            for index, item in enumerate(output["items"])
        ]

    def __repr__(self) -> str:
        return f"<Images {self.name} {self.count} x {self.media_type}>"

    def __iter__(self) -> Iterator[Image]:
        return iter(self.items)

    def __len__(self) -> int:
        return len(self.items)

    def __getitem__(self, index: int) -> Image:
        return self.items[index]


OutputValue = Output | Images


class Result(Mapping[str, OutputValue]):
    """The outputs of a job by name, and `request`, the request as run, with defaults and `seed` filled in."""

    def __init__(self, outputs: dict[str, OutputValue], request: dict[str, Any]) -> None:
        self._outputs = outputs
        self.request = request

    def __getitem__(self, name: str) -> OutputValue:
        return self._outputs[name]

    def __iter__(self) -> Iterator[str]:
        return iter(self._outputs)

    def __len__(self) -> int:
        return len(self._outputs)

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {self._outputs!r}>"
