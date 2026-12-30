"""Writes src/ggen/_kinds.py from openapi.json."""

from __future__ import annotations

import json
import keyword
import re
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = HERE.parent / "src/ggen/_kinds.py"

INPUT_TYPES = {
    "MediaRef": "Media",
    **{name: name for name in ("Box", "GuideMedia", "Point", "Take", "VideoInput", "VoiceReference")},
}
FILE_KEYS = ("name", "type", "mediaType", "size", "sha256", "file")
NESTED_NAMES = {"Video.audio": "Track"}
"""The class of an object inside a file's metadata."""
VIDEO_FORMATS = {
    "video": ("VideoFormats", "The video, with its audio."),
    "frames": (
        "VideoAndFramesFormats",
        "The video, with its audio, and its 0-based `frames` as PNG; a negative one counts from the end.",
    ),
    "images": ("VideoFramesFormats", "Every frame of the video."),
    "image": ("VideoFrameFormats", "The 0-based `frame` of the video; a negative one counts from the end."),
    "audio": ("VideoAudioFormats", "The audio of the video alone."),
    "raster": ("VideoRasterFormats", "The float32 values of every frame of the video."),
}
"""The `formats` of a video by the key that chooses its outputs."""
RESERVED = {"get", "items", "keys", "values", "request"}
JOB_OPTIONS = "id: str | None = None, on_progress: ProgressCallback | None = None, on_log: LogCallback | None = None"


def ref_name(ref: str) -> str:
    return ref.rsplit("/", 1)[-1]


def literal(values: list[Any]) -> str:
    return f"Literal[{', '.join(json.dumps(v) for v in values)}]"


def snake(key: str) -> str:
    return re.sub(r"[A-Z]", lambda m: "_" + m[0].lower(), key)


def capital(key: str) -> str:
    return key[0].upper() + key[1:]


def field_type(path: str, schema: dict[str, Any]) -> str:
    if "$ref" in schema and ref_name(schema["$ref"]) in INPUT_TYPES:
        return INPUT_TYPES[ref_name(schema["$ref"])]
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
        return f"list[{field_type(path, schema['items'])}]"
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


class OutputTypes:
    """The classes of the output files and of what they hold."""

    def __init__(self, schemas: dict[str, Any]) -> None:
        self.schemas = schemas
        self.source: dict[str, str] = {}
        mapping: dict[str, str] = schemas["SessionOutput"]["discriminator"]["mapping"]
        self.classes = {
            kind: ref_name(ref).removeprefix("Session").removesuffix("Output") for kind, ref in mapping.items()
        }
        for kind, name in self.classes.items():
            if name != "Images":
                self.add_file(name, schemas[ref_name(mapping[kind])])

    def add_file(self, name: str, schema: dict[str, Any]) -> None:
        if "file" not in schema["properties"]:
            raise SystemExit(f"{name}: neither a file nor images")
        doc = schema.get("description")
        if schema["properties"]["mediaType"]["enum"] == ["application/json"]:
            content = self.add_data(f"{name}Content", self.schemas[name])
            self.source[name] = (
                f"class {name}(JsonOutput[{content}]):\n"
                f'    """{doc or f"`{name}` as JSON."} `parse` reads it."""\n\n'
                f"    _content = {content}\n"
            )
            return
        lines = [f"class {name}(Output):", *([f'    """{doc}"""', ""] if doc else [])]
        lines += ["    def __init__(self, output: Mapping[str, Any], moves: Moves) -> None:"]
        lines += ["        super().__init__(output, moves)"]
        for key, prop, required in ordered(schema):
            if key in FILE_KEYS:
                continue
            path = f"{name}.{key}"
            typ = self.type_of(path, prop)
            value = f"output[{json.dumps(key)}]" if required else f"output.get({json.dumps(key)})"
            if prop.get("type") == "object":
                absent = "" if required else f" if {value} else None"
                value = f"from_json({typ}, output[{json.dumps(key)}]){absent}"
            if "description" in prop:
                lines.append(f"        #: {prop['description']}")
            lines.append(f"        self.{snake(key)}: {typ}{'' if required else ' | None'} = {value}")
        self.source[name] = "\n".join(lines) + "\n"

    def add_data(self, name: str, schema: dict[str, Any]) -> str:
        """Adds the dataclass `name` of `schema` after those it holds."""
        doc = schema.get("description")
        lines = ["@dataclass(frozen=True)", f"class {name}:", *([f'    """{doc}"""', ""] if doc else [])]
        for key, prop, required in ordered(schema):
            typ = self.type_of(f"{name}.{key}", prop)
            if "description" in prop:
                lines.append(f"    #: {prop['description']}")
            lines.append(f"    {field_name(name, snake(key))}: {typ}{'' if required else ' | None = None'}")
        self.source[name] = "\n".join(lines) + "\n"
        return name

    def type_of(self, path: str, schema: dict[str, Any]) -> str:
        ref = ref_name(schema.get("$ref", ""))
        if ref and ref not in INPUT_TYPES:
            return ref if ref in self.source else self.add_data(ref, self.schemas[ref])
        kind = schema.get("type")
        if kind == "array":
            return f"list[{self.type_of(path, schema['items'])}]"
        if kind == "object":
            return self.add_data(NESTED_NAMES.get(path, path.split(".")[0] + capital(path.split(".")[1])), schema)
        if isinstance(kind, list) and "null" in kind:
            [value] = [k for k in kind if k != "null"]
            return self.type_of(path, {**schema, "type": value}) + " | None"
        return field_type(path, schema)


def ordered(schema: dict[str, Any]) -> list[tuple[str, dict[str, Any], bool]]:
    """Each property and whether it is required, the required ones first, in the order of `required`."""
    properties: dict[str, Any] = schema["properties"]
    required: list[str] = schema.get("required", [])
    return [(key, properties[key], key in required) for key in dict.fromkeys([*required, *properties])]


def result_class(
    name: str,
    kind: str,
    outputs: dict[str, Any],
    note: str,
    output_classes: dict[str, str],
    base: str = "Result",
) -> str:
    lines = [f"class {name}({base}):", f'    """The result of {json.dumps(kind)}{note}."""', ""]
    for key in sorted(outputs):
        if key in RESERVED or keyword.iskeyword(key) or not key.isidentifier():
            raise SystemExit(f"{kind}: output {key} cannot be an attribute")
        cls = output_classes[outputs[key]["type"]]
        lines.append("    @property")
        if outputs[key]["required"]:
            lines.append(f"    def {key}(self) -> {cls}:")
            lines.append(f"        return cast({cls}, self[{json.dumps(key)}])")
        else:
            lines.append(f"    def {key}(self) -> {cls} | None:")
            lines.append(f"        return cast({cls} | None, self.get({json.dumps(key)}))")
        lines.append("")
    return "\n".join(lines).rstrip() + "\n"


class FormatTypes:
    """The TypedDicts of `formats`, which kinds share."""

    def __init__(self) -> None:
        self.source: dict[str, str] = {}

    def add(self, name: str, doc: str, schema: dict[str, Any], *, total: bool) -> str:
        lines = [f"class {name}(TypedDict{'' if total else ', total=False'}):"]
        lines += [f'    """{doc}"""', ""] if doc else []
        for key, prop, required in ordered(schema):
            typ = field_type(f"{name}.{key}", prop)
            lines.append(f"    {field_name(name, key)}: {typ if required or not total else f'NotRequired[{typ}]'}")
        source = "\n".join(lines) + "\n"
        if self.source.setdefault(name, source) != source:
            raise SystemExit(f"{name}: two kinds differ")
        return name

    def add_video(self, key: str, schema: dict[str, Any], *, total: bool = True) -> str:
        name, doc = VIDEO_FORMATS.get(key, (f"Video{capital(key)}Formats", ""))
        return self.add(name, doc, schema, total=total)

    def variants(
        self, kind: str, schema: dict[str, Any], name: str, variants: list[dict[str, Any]]
    ) -> list[tuple[str, str]]:
        """The `formats` parameter and the result of each overload."""
        if "oneOf" not in schema:
            [key] = schema["properties"]
            typ = self.add(f"{capital(key)}Formats", "", schema, total=False)
            return [(f"formats: {typ} | None = None, ", name + "Result")]
        keys = [v["key"] for v in variants]
        main = schema["oneOf"][0]
        [default] = [key for key in main["properties"] if key not in keys]
        alone = self.add_video(default, {"properties": {default: main["properties"][default]}}, total=False)
        types = []
        for key in keys:
            [own] = [s for s in schema["oneOf"] if key in s["properties"]]
            types.append(self.add_video(key, {**own, "required": list(dict.fromkeys([*own.get("required", []), key]))}))
        results = [f"{name}{v['name']}Result" for v in variants]
        return [
            *((f"formats: {typ}, ", result) for typ, result in zip(types, results, strict=True)),
            (f"formats: {alone} | None = None, ", name + "Result"),
            (f"formats: {' | '.join([alone, *types])}, ", " | ".join([name + "Result", *results])),
        ]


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
            f"self, kind: Literal[{json.dumps(kind)}], *, inputs: {name}Inputs, "
            f"{formats}components: {name}Components | None = None, {JOB_OPTIONS}"
        )
        out["run"].append(f"    @overload\n    def run({args}) -> {result}: ...\n")
        out["submit"].append(f"    @overload\n    def submit({args}) -> Job[{result}]: ...\n")
        out["async_run"].append(f"    @overload\n    async def run({args}) -> {result}: ...\n")
    return out


IMPLEMENTATION_ARGS = (
    "self, kind: str, *, inputs: Mapping[str, Any], "
    "formats: Mapping[str, Any] | None = None, components: Mapping[str, Any] | None = None, " + JOB_OPTIONS
)
FETCH_ARGS = "self, kind: str, *, components: Mapping[str, Any] | None = None, verify: bool = False, " + JOB_OPTIONS
FETCH_FORWARD = "kind, components=components, verify=verify, id=id, on_progress=on_progress, on_log=on_log"
FORWARD = "kind, inputs=inputs, formats=formats, components=components, id=id, on_progress=on_progress, on_log=on_log"


def main() -> None:
    schemas: dict[str, Any] = json.loads((ROOT / "openapi.json").read_text(encoding="utf-8"))["components"]["schemas"]
    mapping: dict[str, str] = schemas["JobRequest"]["discriminator"]["mapping"]
    kinds = sorted(k for k in mapping if k != "fetch")

    output_types = OutputTypes(schemas)
    classes = output_types.classes
    format_types = FormatTypes()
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
        types.append(
            typed_dict(
                f"{name}Inputs",
                f"The inputs of {json.dumps(kind)}; an absent key takes the default.",
                props["inputs"],
                total=True,
            )
        )
        types.append(components_dict(f"{name}Components", kind, props["components"]))
        types.append(model_dict(name, kind))
        models.append(f"{name}Model")
        for method, lines in fetch_overloads(kind, name).items():
            methods[method].extend(lines)
        variants = schema.get("x-format-outputs", [])
        note = ", with `formats.video` or no `formats`" if variants else ""
        types.append(result_class(f"{name}Result", kind, schema["x-outputs"], note, classes))
        by_format = []
        for variant in variants:
            cls = f"{name}{variant['name']}Result"
            own, base = variant["outputs"], "Result"
            if own.items() >= schema["x-outputs"].items():
                own, base = {k: v for k, v in own.items() if k not in schema["x-outputs"]}, f"{name}Result"
            types.append(result_class(cls, kind, own, f", with `formats.{variant['key']}`", classes, base))
            by_format.append(f"({json.dumps(variant['key'])}, {cls})")
        results.append(f"    {json.dumps(kind)}: ({name}Result, ({''.join(f + ', ' for f in by_format).rstrip(' ')})),")
        formats = format_types.variants(kind, props["formats"], name, variants)
        for method, lines in overloads(kind, name, formats).items():
            methods[method].extend(lines)

    formats_source = [format_types.source[name] for name in sorted(format_types.source)]
    outputs_source = list(output_types.source.values())
    public = [
        "Box",
        "Component",
        "ComponentWithLoras",
        "ErrorCode",
        "GuideMedia",
        "Kind",
        "Lora",
        "Media",
        "Model",
        "PathRef",
        "Point",
        "Take",
        "UploadRef",
        "VideoFrames",
        "VideoInput",
        "VoiceReference",
        *format_types.source,
        *output_types.source,
    ]
    public += [line.split("(")[0].removeprefix("class ") for line in types]
    exports = "".join(f"    {json.dumps(name)},\n" for name in sorted(public))
    codes = schemas["ErrorCode"]["enum"]
    source = f'''# Generated from openapi.json by scripts/generate.py. Do not edit.
from __future__ import annotations

import os
from collections.abc import Mapping
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any, Literal, NotRequired, TypedDict, cast, overload

from ._outputs import Images, JsonOutput, Moves, Output, Result, from_json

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


class Box(TypedDict):
    """The region [x0, x1) x [y0, y1)."""

    x0: int
    y0: int
    x1: int
    y1: int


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


{(chr(10) * 2).join(formats_source)}

{(chr(10) * 2).join(outputs_source)}

OUTPUT_CLASSES: dict[str, type[Output] | type[Images]] = {{
{chr(10).join(f"    {json.dumps(kind)}: {name}," for kind, name in classes.items())}
}}
"""The class of each output type."""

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
        """Runs a job and waits for it. `inputs`, `formats` and `components` take the keys of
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
