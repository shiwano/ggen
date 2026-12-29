"""Writes src/ggen/_kinds.py from openapi.json."""

from __future__ import annotations

import json
import keyword
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = HERE.parent / "src/ggen/_kinds.py"

OUTPUT_CLASSES = {
    "image": "Image",
    "images": "Images",
    "audio": "Audio",
    "video": "Video",
    "transcript": "Transcript",
    "beats": "Beats",
    "raster": "Raster",
    "intrinsics": "Intrinsics",
    "embedding": "Embedding",
    "detections": "Detections",
    "shots": "Shots",
    "tracks": "Tracks",
    "poses": "Poses",
    "faces": "Faces",
    "caption": "Caption",
    "classes": "Classes",
    "trajectories": "Trajectories",
    "cameras": "Cameras",
}
RESERVED = {"get", "items", "keys", "values", "request"}
JOB_OPTIONS = "id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None"


def ref_name(ref: str) -> str:
    return ref.rsplit("/", 1)[-1]


def literal(values: list[Any]) -> str:
    return f"Literal[{', '.join(json.dumps(v) for v in values)}]"


def field_type(path: str, schema: dict[str, Any]) -> str:
    if ref_name(schema.get("$ref", "")) == "Box":
        return "Box"
    if "enum" in schema:
        return literal(schema["enum"])
    kind = schema.get("type")
    if kind == "integer":
        return "int"
    if kind == "number":
        return "float"
    if kind == "string":
        return "str"
    if kind == "boolean":
        return "bool"
    if kind == "array":
        items = schema["items"]
        ref = ref_name(items.get("$ref", ""))
        if ref == "MediaRef":
            return "list[Media]"
        if ref == "GuideMedia":
            return "list[GuideMedia]"
        if ref == "VideoInput":
            return "list[VideoInput]"
        if ref == "Take":
            return "list[Take]"
        if ref == "VoiceReference":
            return "list[VoiceReference]"
        if ref == "Point":
            return "list[Point]"
        if ref == "Box":
            return "list[Box]"
        if items.get("type") == "integer":
            return "list[int]"
    raise SystemExit(f"{path}: unsupported schema {schema}")


def field_name(path: str, key: str) -> str:
    if keyword.iskeyword(key) or not key.isidentifier():
        raise SystemExit(f"{path}: {key} cannot be a TypedDict key")
    return key


def typed_dict(name: str, doc: str, schema: dict[str, Any], *, total: bool) -> str:
    required = set(schema.get("required", []))
    lines = [f"class {name}(TypedDict{'' if total else ', total=False'}):", f'    """{doc}"""', ""]
    for key in sorted(schema.get("properties", {})):
        typ = field_type(f"{name}.{key}", schema["properties"][key])
        if total and key not in required:
            typ = f"NotRequired[{typ}]"
        lines.append(f"    {field_name(name, key)}: {typ}")
    return "\n".join(lines) + "\n"


def components_dict(name: str, kind: str, schema: dict[str, Any]) -> str:
    doc = f"The components of {json.dumps(kind)}; an absent key takes the default."
    lines = [f"class {name}(TypedDict, total=False):", f'    """{doc}"""', ""]
    for key in sorted(schema.get("properties", {})):
        ref = ref_name(schema["properties"][key]["$ref"])
        if ref not in ("Component", "ComponentWithLoras"):
            raise SystemExit(f"{kind}: components.{key}: unexpected {ref}")
        lines.append(f"    {field_name(name, key)}: {ref}")
    return "\n".join(lines) + "\n"


def result_class(name: str, kind: str, outputs: dict[str, Any], note: str, base: str = "Result") -> str:
    lines = [f"class {name}({base}):", f'    """The result of {json.dumps(kind)}{note}."""', ""]
    for key in sorted(outputs):
        if key in RESERVED or keyword.iskeyword(key) or not key.isidentifier():
            raise SystemExit(f"{kind}: output {key} cannot be an attribute")
        cls = OUTPUT_CLASSES[outputs[key]["type"]]
        lines.append("    @property")
        if outputs[key]["required"]:
            lines.append(f"    def {key}(self) -> {cls}:")
            lines.append(f"        return cast({cls}, self[{json.dumps(key)}])")
        else:
            lines.append(f"    def {key}(self) -> {cls} | None:")
            lines.append(f"        return cast({cls} | None, self.get({json.dumps(key)}))")
        lines.append("")
    return "\n".join(lines).rstrip() + "\n"


FORMAT_TYPES = {
    "frames": "VideoAndFramesFormats",
    "images": "VideoFramesFormats",
    "image": "VideoFrameFormats",
    "audio": "VideoAudioFormats",
    "raster": "VideoRasterFormats",
}
VARIANT_KEYS = {
    "frames": ("frames", "video"),
    "images": ("images",),
    "image": ("frame", "image"),
    "audio": ("audio",),
    "raster": ("raster",),
}


def formats_variants(
    kind: str, schema: dict[str, Any] | None, name: str, variants: list[dict[str, Any]]
) -> list[tuple[str, str]]:
    """The `formats` parameter and the result of each overload."""
    if schema is None:
        return [("", name + "Result")]
    if "oneOf" in schema:
        types = [FORMAT_TYPES[v["key"]] for v in variants]
        expected = sorted({VARIANT_KEYS[key] for key in (v["key"] for v in variants)})
        if sorted(tuple(sorted(v.get("properties", {}))) for v in schema["oneOf"]) != expected:
            raise SystemExit(f"{kind}: unsupported formats")
        out = [(f"formats: {typ}, ", f"{name}{v['name']}Result") for v, typ in zip(variants, types, strict=True)]
        default = ("formats: VideoFormats | None = None, ", name + "Result")
        results = " | ".join([name + "Result"] + [f"{name}{v['name']}Result" for v in variants])
        either = (f"formats: {' | '.join(['VideoFormats', *types])}, ", results)
        return [*out, default, either]
    keys = sorted(schema.get("properties", {}))
    if keys == ["audio"]:
        return [("formats: AudioFormats | None = None, ", name + "Result")]
    if keys == ["image"]:
        return [("formats: ImageFormats | None = None, ", name + "Result")]
    if keys == ["transcript"]:
        return [("formats: TranscriptFormats | None = None, ", name + "Result")]
    if keys == ["beats"]:
        return [("formats: BeatsFormats | None = None, ", name + "Result")]
    if keys == ["raster"]:
        return [("formats: RasterFormats | None = None, ", name + "Result")]
    if keys == ["embedding"]:
        return [("formats: EmbeddingFormats | None = None, ", name + "Result")]
    if keys == ["detections"]:
        return [("formats: DetectionsFormats | None = None, ", name + "Result")]
    if keys == ["shots"]:
        return [("formats: ShotsFormats | None = None, ", name + "Result")]
    if keys == ["tracks"]:
        return [("formats: TracksFormats | None = None, ", name + "Result")]
    if keys == ["poses"]:
        return [("formats: PosesFormats | None = None, ", name + "Result")]
    if keys == ["faces"]:
        return [("formats: FacesFormats | None = None, ", name + "Result")]
    if keys == ["caption"]:
        return [("formats: CaptionFormats | None = None, ", name + "Result")]
    if keys == ["classes"]:
        return [("formats: ClassesFormats | None = None, ", name + "Result")]
    if keys == ["trajectories"]:
        return [("formats: TrajectoriesFormats | None = None, ", name + "Result")]
    raise SystemExit(f"{kind}: unsupported formats")


def model_dict(name: str, kind: str) -> str:
    return (
        f"class {name}Model(TypedDict):\n"
        f'    """The kind {json.dumps(kind)}, with the components that replace its defaults."""\n\n'
        f"    kind: Literal[{json.dumps(kind)}]\n"
        f"    components: NotRequired[{name}Components]\n"
    )


def fetch_overloads(kind: str, name: str) -> dict[str, list[str]]:
    args = (
        f"self, kind: Literal[{json.dumps(kind)}], *, components: {name}Components | None = None, "
        f"verify: bool = False, {JOB_OPTIONS}"
    )
    return {
        "fetch": [f"    @overload\n    def fetch({args}) -> None: ...\n"],
        "submit_fetch": [f"    @overload\n    def submit_fetch({args}) -> Job[None]: ...\n"],
        "async_fetch": [f"    @overload\n    async def fetch({args}) -> None: ...\n"],
    }


def overloads(kind: str, name: str, variants: list[tuple[str, str]]) -> dict[str, list[str]]:
    out: dict[str, list[str]] = {"run": [], "submit": [], "async_run": []}
    for formats, result in variants:
        args = (
            f"self, kind: Literal[{json.dumps(kind)}], *, inputs: {name}Inputs, params: {name}Params | None = None, "
            f"{formats}components: {name}Components | None = None, {JOB_OPTIONS}"
        )
        out["run"].append(f"    @overload\n    def run({args}) -> {result}: ...\n")
        out["submit"].append(f"    @overload\n    def submit({args}) -> Job[{result}]: ...\n")
        out["async_run"].append(f"    @overload\n    async def run({args}) -> {result}: ...\n")
    return out


IMPLEMENTATION_ARGS = (
    "self, kind: str, *, inputs: Mapping[str, Any], params: Mapping[str, Any] | None = None, "
    "formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, " + JOB_OPTIONS
)
FETCH_ARGS = "self, kind: str, *, components: Mapping[str, Any] | None = None, verify: bool = False, " + JOB_OPTIONS
FETCH_FORWARD = "kind, components=components, verify=verify, id=id, on_progress=on_progress, on_log=on_log"
FORWARD = (
    "kind, inputs=inputs, params=params, formats=formats, components=components, id=id, "
    "on_progress=on_progress, on_log=on_log"
)


def main() -> None:
    schemas: dict[str, Any] = json.loads((ROOT / "openapi.json").read_text(encoding="utf-8"))["components"]["schemas"]
    mapping: dict[str, str] = schemas["JobRequest"]["discriminator"]["mapping"]
    kinds = sorted(k for k in mapping if k != "fetch")

    media = []
    types = []
    results = []
    models = []
    methods: dict[str, list[str]] = {
        "run": [],
        "submit": [],
        "async_run": [],
        "fetch": [],
        "submit_fetch": [],
        "async_fetch": [],
    }
    for kind in kinds:
        schema_name = ref_name(mapping[kind])
        schema = schemas[schema_name]
        props = schema["properties"]
        name = schema_name.removesuffix("Request")
        media.append(
            f"    {json.dumps(kind)}: ({''.join(json.dumps(k) + ', ' for k in schema['x-media-inputs']).rstrip(' ')}),"
        )
        types.append(typed_dict(f"{name}Inputs", f"The inputs of {json.dumps(kind)}.", props["inputs"], total=True))
        types.append(
            typed_dict(
                f"{name}Params",
                f"The params of {json.dumps(kind)}; an absent key takes the default.",
                props["params"],
                total=False,
            )
        )
        types.append(components_dict(f"{name}Components", kind, props["components"]))
        types.append(model_dict(name, kind))
        models.append(f"{name}Model")
        for method, lines in fetch_overloads(kind, name).items():
            methods[method].extend(lines)
        variants = schema.get("x-format-outputs", [])
        note = ", with `formats.video` or no `formats`" if variants else ""
        types.append(result_class(f"{name}Result", kind, schema["x-outputs"], note))
        by_format = []
        for variant in variants:
            cls = f"{name}{variant['name']}Result"
            own, base = variant["outputs"], "Result"
            if own.items() >= schema["x-outputs"].items():
                own, base = {k: v for k, v in own.items() if k not in schema["x-outputs"]}, f"{name}Result"
            types.append(result_class(cls, kind, own, f", with `formats.{variant['key']}`", base))
            by_format.append(f"({json.dumps(variant['key'])}, {cls})")
        results.append(f"    {json.dumps(kind)}: ({name}Result, ({''.join(f + ', ' for f in by_format).rstrip(' ')})),")
        formats = formats_variants(kind, props.get("formats"), name, variants)
        for method, lines in overloads(kind, name, formats).items():
            methods[method].extend(lines)

    public = [
        "AudioFormats",
        "BeatsFormats",
        "Box",
        "Component",
        "ComponentWithLoras",
        "DetectionsFormats",
        "EmbeddingFormats",
        "ErrorCode",
        "GuideMedia",
        "Kind",
        "Lora",
        "Media",
        "Model",
        "PathRef",
        "Point",
        "RasterFormats",
        "VoiceReference",
        "ShotsFormats",
        "TracksFormats",
        "PosesFormats",
        "FacesFormats",
        "CaptionFormats",
        "ClassesFormats",
        "TrajectoriesFormats",
        "Take",
        "UploadRef",
        "ImageFormats",
        "TranscriptFormats",
        "VideoAndFramesFormats",
        "VideoAudioFormats",
        "VideoFormats",
        "VideoFrameFormats",
        "VideoFramesFormats",
        "VideoFrames",
        "VideoRasterFormats",
        "VideoInput",
    ]
    public += [line.split("(")[0].removeprefix("class ") for line in types]
    exports = "".join(f"    {json.dumps(name)},\n" for name in sorted(public))
    codes = schemas["ErrorCode"]["enum"]
    source = f'''# Generated from openapi.json by scripts/generate.py. Do not edit.
from __future__ import annotations

import os
from collections.abc import Mapping
from typing import TYPE_CHECKING, Any, Literal, NotRequired, TypedDict, cast, overload

from ._outputs import (
    Audio,
    Beats,
    Box,
    Cameras,
    Caption,
    Classes,
    Detections,
    Embedding,
    Faces,
    Image,
    Images,
    Intrinsics,
    Poses,
    Raster,
    Result,
    Shots,
    Tracks,
    Trajectories,
    Transcript,
    Video,
)

if TYPE_CHECKING:
    from ._client import Job, LogCallback, ProgressCallback

ErrorCode = {literal(codes)}
"""The server's error codes."""

Kind = {literal(kinds)}

class PathRef(TypedDict):
    path: str


class UploadRef(TypedDict):
    upload: str


Media = str | os.PathLike[str] | PathRef | UploadRef
"""A media file: its path, or a reference as the request JSON holds it."""


class GuideMedia(TypedDict):
    frame: int
    path: NotRequired[str]
    upload: NotRequired[str]


class VideoFrames(TypedDict):
    frames: list[Media]
    fps: float
    audio: NotRequired[Media]


VideoInput = Media | VideoFrames
"""A WebM file, or a video given as frames."""


class Take(TypedDict):
    text: str
    audio: Media


class VoiceReference(TypedDict):
    audio: Media
    text: NotRequired[str]


class Point(TypedDict):
    """A pixel; `foreground`, true by default, is whether it belongs to the subject."""

    x: int
    y: int
    foreground: NotRequired[bool]


class Lora(TypedDict):
    file: str
    sha256: NotRequired[str]
    strength: NotRequired[float]
    url: NotRequired[str]


class Component(TypedDict, total=False):
    file: str
    sha256: str
    url: str


class ComponentWithLoras(TypedDict, total=False):
    file: str
    loras: list[Lora]
    sha256: str
    url: str


class AudioFormats(TypedDict, total=False):
    audio: Literal["wav", "ogg"]


class BeatsFormats(TypedDict, total=False):
    beats: Literal["json"]


class DetectionsFormats(TypedDict, total=False):
    detections: Literal["json"]


class EmbeddingFormats(TypedDict, total=False):
    embedding: Literal["json"]


class ImageFormats(TypedDict, total=False):
    image: Literal["png"]


class RasterFormats(TypedDict, total=False):
    raster: Literal["f32"]


class ShotsFormats(TypedDict, total=False):
    shots: Literal["json"]


class TracksFormats(TypedDict, total=False):
    tracks: Literal["json"]


class PosesFormats(TypedDict, total=False):
    poses: Literal["json"]


class FacesFormats(TypedDict, total=False):
    faces: Literal["json"]


class CaptionFormats(TypedDict, total=False):
    caption: Literal["json"]


class ClassesFormats(TypedDict, total=False):
    classes: Literal["json"]


class TrajectoriesFormats(TypedDict, total=False):
    trajectories: Literal["json"]


class TranscriptFormats(TypedDict, total=False):
    transcript: Literal["json"]


class VideoFormats(TypedDict, total=False):
    """The video, with its audio."""

    video: Literal["webm"]


class VideoAndFramesFormats(TypedDict):
    """The video, with its audio, and its 0-based `frames` as PNG; a negative one counts from the end."""

    video: NotRequired[Literal["webm"]]
    frames: list[int]


class VideoFramesFormats(TypedDict):
    """Every frame of the video."""

    images: Literal["png"]


class VideoFrameFormats(TypedDict):
    """The 0-based `frame` of the video; a negative one counts from the end."""

    image: Literal["png"]
    frame: int


class VideoAudioFormats(TypedDict):
    """The audio of the video alone."""

    audio: Literal["wav", "ogg"]


class VideoRasterFormats(TypedDict):
    """The float32 values of every frame of the video."""

    raster: Literal["f32"]


MEDIA_INPUTS: dict[str, tuple[str, ...]] = {{
{chr(10).join(media)}
}}
"""The input keys of each kind that hold files."""


{(chr(10) * 2).join(types)}

Model = {" | ".join(models)}
"""A kind, with the components that replace its defaults."""

RESULTS: dict[str, tuple[type[Result], tuple[tuple[str, type[Result]], ...]]] = {{
{chr(10).join(results)}
}}
"""The result class of each kind, and the `formats` key and the result class of each other `formats`."""


class SyncKinds:
{chr(10).join(methods["run"])}
    def run({IMPLEMENTATION_ARGS}) -> Any:
        """Runs a job and waits for it. `inputs`, `params`, `formats` and `components` take the keys of
        the request JSON; a media input is a file path. `on_progress` receives each `Progress` and
        `on_log` each `LogRecord`, on the thread that reads the session. `id` is the job ID, a random
        UUID by default. An interrupt while waiting cancels the job."""
        return self._run_kind({FORWARD})

{chr(10).join(methods["submit"])}
    def submit({IMPLEMENTATION_ARGS}) -> Any:
        """Submits a job and returns its `Job` at once. Takes the arguments of `run`."""
        return self._submit({FORWARD})

{chr(10).join(methods["fetch"])}
    def fetch({FETCH_ARGS}) -> None:
        """Downloads the weights `kind` loads, the defaults with `components` in their place, without
        running the model, and waits for it. `verify` computes the SHA-256 of each weight already in `model_dir`
        instead of trusting its record. Takes the job options of `run`."""
        self._fetch({FETCH_FORWARD})

{chr(10).join(methods["submit_fetch"])}
    def submit_fetch({FETCH_ARGS}) -> Job[None]:
        """Submits the job of `fetch` and returns its `Job` at once."""
        return self._submit_fetch({FETCH_FORWARD})

    def _run_kind({IMPLEMENTATION_ARGS}) -> Any:
        raise NotImplementedError

    def _submit({IMPLEMENTATION_ARGS}) -> Any:
        raise NotImplementedError

    def _fetch({FETCH_ARGS}) -> None:
        raise NotImplementedError

    def _submit_fetch({FETCH_ARGS}) -> Job[None]:
        raise NotImplementedError


__all__ = [
{exports}]


class AsyncKinds:
{chr(10).join(methods["async_run"])}
    async def run({IMPLEMENTATION_ARGS}) -> Any:
        """Runs a job and waits for it. Takes the arguments of `GGen.run`; `on_progress` and
        `on_log` run on the event loop. Cancelling the task cancels the job."""
        return await self._run_kind({FORWARD})

{chr(10).join(methods["async_fetch"])}
    async def fetch({FETCH_ARGS}) -> None:
        """Downloads the weights `kind` loads, the defaults with `components` in their place, without
        running the model, and waits for it. `verify` computes the SHA-256 of each weight already in `model_dir`
        instead of trusting its record. Takes the job options of `run`."""
        await self._fetch({FETCH_FORWARD})

    async def _run_kind({IMPLEMENTATION_ARGS}) -> Any:
        raise NotImplementedError

    async def _fetch({FETCH_ARGS}) -> None:
        raise NotImplementedError
'''
    OUT.write_text(source, encoding="utf-8")


if __name__ == "__main__":
    main()
