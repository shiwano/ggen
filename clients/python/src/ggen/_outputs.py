from __future__ import annotations

import asyncio
import errno
import json
import os
import shutil
import threading
import uuid
from collections.abc import Iterator, Mapping
from dataclasses import dataclass
from typing import Any, BinaryIO, Literal, TypedDict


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


class Image(Output):
    def __init__(self, output: Mapping[str, Any], moves: Moves) -> None:
        super().__init__(output, moves)
        self.width: int = output["width"]
        self.height: int = output["height"]


class Audio(Output):
    def __init__(self, output: Mapping[str, Any], moves: Moves) -> None:
        super().__init__(output, moves)
        self.sample_rate: int = output["sampleRate"]
        self.channels: int = output["channels"]


@dataclass(frozen=True)
class Track:
    sample_rate: int
    channels: int


class Video(Output):
    """`count` is the number of frames; `audio` is the audio track, or None."""

    def __init__(self, output: Mapping[str, Any], moves: Moves) -> None:
        super().__init__(output, moves)
        self.width: int = output["width"]
        self.height: int = output["height"]
        self.fps: float = output["fps"]
        self.count: int = output["count"]
        audio = output.get("audio")
        self.audio: Track | None = Track(sample_rate=audio["sampleRate"], channels=audio["channels"]) if audio else None


@dataclass(frozen=True)
class TranscriptSpan:
    """A part of a transcript: a word, a character, a tokenizer piece or a speaker's turn by the family
    and the language. `start` and `end` are seconds from the start of the audio; `speaker` is None when
    the family does not tell speakers apart."""

    text: str
    start: float
    end: float
    speaker: str | None


@dataclass(frozen=True)
class TranscriptContent:
    """`language` is the language's code, or None when no speech was heard; `spans` are the parts of `text` in order."""

    text: str
    language: str | None
    spans: list[TranscriptSpan]


class Transcript(Output):
    """A transcript as JSON; `parse` reads it."""

    def parse(self) -> TranscriptContent:
        """The transcript in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return TranscriptContent(
            text=data["text"],
            language=data["language"],
            spans=[
                TranscriptSpan(text=s["text"], start=s["start"], end=s["end"], speaker=s["speaker"])
                for s in data["spans"]
            ],
        )

    async def parse_async(self) -> TranscriptContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class BeatsContent:
    """Each beat's time in seconds from the start of the audio, in order; `downbeats` are the beats that start a bar."""

    beats: list[float]
    downbeats: list[float]


class Beats(Output):
    """Beats as JSON; `parse` reads them."""

    def parse(self) -> BeatsContent:
        """The beats in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return BeatsContent(beats=data["beats"], downbeats=data["downbeats"])

    async def parse_async(self) -> BeatsContent:
        return await asyncio.to_thread(self.parse)


class Raster(Output):
    """Float32 values without a header, `channels` per pixel, row by row from the top left; for video, every frame."""

    def __init__(self, output: Mapping[str, Any], moves: Moves) -> None:
        super().__init__(output, moves)
        self.width: int = output["width"]
        self.height: int = output["height"]
        self.channels: int = output["channels"]
        self.dtype: Literal["float32"] = output["dtype"]
        self.byte_order: Literal["little"] = output["byteOrder"]
        self.layout: Literal["hwc"] = output["layout"]
        #: The number of frames, for video.
        self.count: int | None = output.get("count")
        #: For video.
        self.fps: float | None = output.get("fps")


@dataclass(frozen=True)
class IntrinsicsContent:
    """The 3x3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5)."""

    matrix: list[list[float]]


class Intrinsics(Output):
    """Camera intrinsics as JSON; `parse` reads them."""

    def parse(self) -> IntrinsicsContent:
        """The intrinsics in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return IntrinsicsContent(matrix=data["matrix"])

    async def parse_async(self) -> IntrinsicsContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class EmbeddingContent:
    """A unit-length vector: the dot product of two is their cosine similarity."""

    vector: list[float]


class Embedding(Output):
    """An embedding as JSON; `parse` reads it."""

    def parse(self) -> EmbeddingContent:
        """The embedding in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return EmbeddingContent(vector=data["vector"])

    async def parse_async(self) -> EmbeddingContent:
        return await asyncio.to_thread(self.parse)


class Box(TypedDict):
    """The region [x0, x1) x [y0, y1)."""

    x0: int
    y0: int
    x1: int
    y1: int


@dataclass(frozen=True)
class Detection:
    """An object found in an image: its region, the name of its class and a score from 0 to 1."""

    box: Box
    label: str
    score: float


@dataclass(frozen=True)
class DetectionsContent:
    """The objects found, by descending score."""

    detections: list[Detection]


class Detections(Output):
    """Detections as JSON; `parse` reads them."""

    def parse(self) -> DetectionsContent:
        """The detections in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return DetectionsContent(
            detections=[Detection(box=d["box"], label=d["label"], score=d["score"]) for d in data["detections"]],
        )

    async def parse_async(self) -> DetectionsContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class Shot:
    """The frames [start, end) of a video."""

    start: int
    end: int


@dataclass(frozen=True)
class ShotsContent:
    """The frame rate of the video and its shots, in order."""

    fps: float
    shots: list[Shot]


class Shots(Output):
    """Shots as JSON; `parse` reads them."""

    def parse(self) -> ShotsContent:
        """The shots in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return ShotsContent(fps=data["fps"], shots=[Shot(start=s["start"], end=s["end"]) for s in data["shots"]])

    async def parse_async(self) -> ShotsContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class TrackedBox:
    """Where an object is in a 0-based frame of a video, with a score from 0 to 1."""

    frame: int
    score: float
    box: Box


@dataclass(frozen=True)
class ObjectTrack:
    """An object followed through a video: the name of its class and its boxes, by frame."""

    id: int
    label: str
    boxes: list[TrackedBox]


@dataclass(frozen=True)
class TracksContent:
    """The frame rate of the video and its objects, by `id`."""

    fps: float
    tracks: list[ObjectTrack]


class Tracks(Output):
    """Tracks as JSON; `parse` reads them."""

    def parse(self) -> TracksContent:
        """The tracks in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return TracksContent(
            fps=data["fps"],
            tracks=[
                ObjectTrack(
                    id=t["id"],
                    label=t["label"],
                    boxes=[TrackedBox(frame=b["frame"], score=b["score"], box=b["box"]) for b in t["boxes"]],
                )
                for t in data["tracks"]
            ],
        )

    async def parse_async(self) -> TracksContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class Keypoint:
    """A point of a body, in pixels from the top left of the image. At a `score` of 0 or below, it has no meaning."""

    x: float
    y: float
    score: float


@dataclass(frozen=True)
class Pose:
    """A person in an image: the 133 keypoints of COCO-WholeBody in its order."""

    keypoints: list[Keypoint]


@dataclass(frozen=True)
class PosesContent:
    """The people, in the order of the boxes given."""

    poses: list[Pose]


class Poses(Output):
    """Poses as JSON; `parse` reads them."""

    def parse(self) -> PosesContent:
        """The poses in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return PosesContent(
            poses=[
                Pose(keypoints=[Keypoint(x=k["x"], y=k["y"], score=k["score"]) for k in p["keypoints"]])
                for p in data["poses"]
            ]
        )

    async def parse_async(self) -> PosesContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class Landmark:
    """A point of a face, in pixels from the top left of the image."""

    x: float
    y: float


@dataclass(frozen=True)
class Face:
    """A face found in an image.

    `landmarks` are, in order, the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner.
    """

    box: Box
    landmarks: list[Landmark]
    score: float


@dataclass(frozen=True)
class FacesContent:
    """The faces found, by descending score."""

    faces: list[Face]


class Faces(Output):
    """Faces as JSON; `parse` reads them."""

    def parse(self) -> FacesContent:
        """The faces in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return FacesContent(
            faces=[
                Face(box=p["box"], landmarks=[Landmark(x=k["x"], y=k["y"]) for k in p["landmarks"]], score=p["score"])
                for p in data["faces"]
            ]
        )

    async def parse_async(self) -> FacesContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class CaptionContent:
    """What the image or video shows, in English."""

    text: str


class Caption(Output):
    """Caption as JSON; `parse` reads them."""

    def parse(self) -> CaptionContent:
        """The caption in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return CaptionContent(text=data["text"])

    async def parse_async(self) -> CaptionContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class ClassScore:
    """How likely a class is: `score` is from 0 to 1, and those of all classes add up to 1."""

    label: str
    score: float


@dataclass(frozen=True)
class ClassesContent:
    """Every class of the model, by descending score."""

    classes: list[ClassScore]


class Classes(Output):
    """Classes as JSON; `parse` reads them."""

    def parse(self) -> ClassesContent:
        """The classes in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return ClassesContent(classes=[ClassScore(label=p["label"], score=p["score"]) for p in data["classes"]])

    async def parse_async(self) -> ClassesContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class TrackedPoint:
    """Where a point is in a frame, in pixels from the top left. Where it is not `visible`, its place is a guess."""

    x: float
    y: float
    visible: bool


@dataclass(frozen=True)
class Trajectory:
    """Where a point goes through a video, by frame."""

    positions: list[TrackedPoint]


@dataclass(frozen=True)
class TrajectoriesContent:
    """One trajectory for each point given, in its order."""

    fps: float
    trajectories: list[Trajectory]


class Trajectories(Output):
    """Trajectories as JSON; `parse` reads them."""

    def parse(self) -> TrajectoriesContent:
        """The trajectories in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return TrajectoriesContent(
            fps=data["fps"],
            trajectories=[
                Trajectory(positions=[TrackedPoint(x=k["x"], y=k["y"], visible=k["visible"]) for k in p["positions"]])
                for p in data["trajectories"]
            ],
        )

    async def parse_async(self) -> TrajectoriesContent:
        return await asyncio.to_thread(self.parse)


@dataclass(frozen=True)
class Camera:
    """The camera that a frame was taken with.

    `intrinsics` is the 3x3 camera matrix in pixels, and `extrinsics` the 3x4 matrix [R | t], with which the point p of
    the world is at R p + t from the camera. Both are row by row.
    """

    intrinsics: list[list[float]]
    extrinsics: list[list[float]]


@dataclass(frozen=True)
class CamerasContent:
    """The camera of each frame of a video."""

    fps: float
    cameras: list[Camera]


class Cameras(Output):
    """Cameras as JSON; `parse` reads them."""

    def parse(self) -> CamerasContent:
        """The cameras in the file."""
        with open(self.file, encoding="utf-8") as f:
            data = json.load(f)
        return CamerasContent(
            fps=data["fps"],
            cameras=[Camera(intrinsics=p["intrinsics"], extrinsics=p["extrinsics"]) for p in data["cameras"]],
        )

    async def parse_async(self) -> CamerasContent:
        return await asyncio.to_thread(self.parse)


class Images:
    """Frames, each an `Image` in `items`."""

    def __init__(self, output: Mapping[str, Any], moves: Moves) -> None:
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


_CLASSES: dict[str, type[Output] | type[Images]] = {
    "image": Image,
    "images": Images,
    "audio": Audio,
    "video": Video,
    "transcript": Transcript,
    "beats": Beats,
    "raster": Raster,
    "intrinsics": Intrinsics,
    "embedding": Embedding,
    "detections": Detections,
    "shots": Shots,
    "tracks": Tracks,
    "poses": Poses,
    "faces": Faces,
    "caption": Caption,
    "classes": Classes,
    "trajectories": Trajectories,
    "cameras": Cameras,
}


def to_output(output: Mapping[str, Any], moves: Moves) -> OutputValue:
    return _CLASSES[output["type"]](output, moves)
