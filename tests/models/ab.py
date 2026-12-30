import argparse
import array
import hashlib
import http.client
import json
import math
import os
import re
import struct
import subprocess
import urllib.error
import wave
import zlib
from datetime import datetime
from pathlib import Path

from client import (
    MEDIA_TYPES,
    MODEL_DIR,
    TERMINAL,
    cuda_gpu_id,
    memory,
    reserve_cuda_memory,
    server,
    upload_id,
)
from compare import compare_sessions, mismatches

ROOT = Path(__file__).resolve().parent
CROSS_ENGINES = {
    "cross-engine/stable_audio-krea2": ("stable_audio/generate", "krea2/generate"),
    "cross-engine/moge3-krea2": ("moge3/geometry", "krea2/generate"),
    "cross-engine/stable_audio-moge3": ("stable_audio/generate", "moge3/geometry"),
}
FAILURES = (
    RuntimeError,
    OSError,
    ValueError,
    SystemExit,
    AssertionError,
    http.client.HTTPException,
    subprocess.TimeoutExpired,
)
EXTENSIONS = {media: suffix for suffix, media in MEDIA_TYPES.items()}


def media_files():
    files = {}
    for path in sorted((ROOT / "media").iterdir()):
        files[upload_id(path.read_bytes())] = path
    return files


def uploads(value):
    if isinstance(value, dict):
        if isinstance(value.get("upload"), str):
            yield value["upload"]
        for item in value.values():
            yield from uploads(item)
    elif isinstance(value, list):
        for item in value:
            yield from uploads(item)


def select(names):
    root = ROOT / "cases"
    cases = sorted(
        path.relative_to(root).with_suffix("").as_posix()
        for path in root.glob("*/*.json")
    )
    cases.extend(CROSS_ENGINES)
    if not names:
        return cases
    chosen = [case for case in cases if case in names or case.split("/")[0] in names]
    missing = [
        name
        for name in names
        if not any(name in (case, case.split("/")[0]) for case in cases)
    ]
    if missing:
        raise SystemExit(f"unknown case: {', '.join(missing)}")
    return chosen


def audio_kinds():
    kinds = set()
    for path in (ROOT.parents[1] / "src" / "operations").glob("*.json"):
        operation = json.loads(path.read_text())
        if isinstance(operation["components"].get("model", {}).get("packageFile"), str):
            variant = f":{operation['variant']}" if operation.get("variant") else ""
            kinds.add(f"{operation['family']}{variant}/{operation['operation']}")
    return kinds


def kinds(binary):
    """The kinds `binary` runs, from the choices `ggen run --help` lists."""
    text = subprocess.run(
        [binary, "run", "--help"], capture_output=True, text=True, check=True
    ).stdout
    match = re.search(r"\[possible values: ([^\]]*)\]", text)
    return set(match[1].split(", ")) if match else set()


def fraction_problems(timeline, audio):
    """What breaks the fraction's rules in a job's (seconds, status, fraction) timeline."""
    problems = []
    previous, highest = None, None
    for _, status, fraction in timeline:
        if status != previous:
            previous, highest = status, None
        if fraction is None:
            continue
        if (
            highest is not None
            and fraction < highest
            and f"{status} decreases" not in problems
        ):
            problems.append(f"{status} decreases")
        highest = max(fraction, highest or 0)
    running = [
        (at, fraction) for at, status, fraction in timeline if status == "running"
    ]
    if not running:
        return problems
    start = running[0][0]
    end = next((at for at, status, _ in timeline if status in TERMINAL), running[-1][0])
    if not audio and all(fraction is None for _, fraction in running):
        problems.append("running stays null")
    early = next(
        (at for at, fraction in running if fraction is not None and fraction > 0.95),
        None,
    )
    if early is not None and end > start and (early - start) / (end - start) < 0.5:
        problems.append(
            f"running passes 0.95 at {(early - start) / (end - start):.0%} of its time"
        )
    return problems


def seconds(job, start, end):
    if job.get(start) is None or job.get(end) is None:
        return None
    parse = lambda value: datetime.fromisoformat(value.replace("Z", "+00:00"))
    return (parse(job[end]) - parse(job[start])).total_seconds()


def submit(client, request, media, out):
    timeline = []
    try:
        for upload in sorted(set(uploads(request["inputs"]))):
            client.upload(media[upload])
        job = client.wait(client.submit("ab", request), timeline=timeline)
    except urllib.error.HTTPError as error:
        return {"error": json.loads(error.read())["error"]}
    if job["status"] != "succeeded":
        return {"error": job["error"], "log": client.log("ab")}
    out.mkdir(parents=True, exist_ok=True)
    outputs = {}
    for output, path, data in client.outputs(job):
        name = output["name"]
        if output["type"] == "images":
            file = out / f"{name}-{int(path.split('/')[1]):06d}.png"
        else:
            file = out / (name + EXTENSIONS[output["mediaType"]])
        file.write_bytes(data)
        outputs.setdefault(name, []).append(file)
    return {
        "outputs": outputs,
        "seconds": seconds(job, "createdAt", "finishedAt"),
        "timeline": timeline,
    }


def execute(binary, args, request, media, out):
    try:
        with (
            server(binary, args.backend, args.model_dir) as client,
            memory(client.pid, args.backend) as peak,
        ):
            result = submit(client, request, media, out)
    except FAILURES as error:
        message = " ".join(f"{type(error).__name__}: {error}".split())
        return {"error": {"message": message}}
    result["peak"] = peak.get(
        "deviceUsedBytes" if args.backend == "cuda" else "rssBytes"
    )
    return result


def base_identity(args):
    """What the base's results depend on besides the request; None if unknown."""
    if args.backend not in ("cuda", "cpu"):
        return None
    binary = Path(args.base).resolve()
    engines = binary.parents[1] / "engines" / args.backend
    prebuilt = [
        Path(os.environ[key])
        for key in ("GGEN_PREBUILT_SD", "GGEN_PREBUILT_AUDIO", "GGEN_PREBUILT_IMAGING")
        if os.environ.get(key)
    ]
    libraries = sorted(
        path
        for directory in (engines, *prebuilt)
        for path in directory.rglob("*")
        if path.is_file() and re.search(r"\.(so|dylib|dll)\b", path.name)
    )
    return {
        "build": {str(path): digest(path) for path in (binary, *libraries)},
        "environment": environment(args.backend),
        "devices": json.loads(
            subprocess.run(
                [binary, "devices"], capture_output=True, text=True, check=True
            ).stdout
        ),
        "variables": {
            key: value
            for key, value in sorted(os.environ.items())
            if key.startswith(("CUDA_", "GGML_"))
        },
        "backend": args.backend,
        "modelDirs": [str(Path(path).resolve()) for path in args.model_dir],
        "reserveMib": args.reserve_mib,
    }


def cache_key(identity, *requests):
    return identity and {**identity, "requests": list(requests)}


def load_cached(path, key):
    if key is None:
        return None
    try:
        cached = json.loads(path.read_text())
    except (OSError, ValueError):
        return None
    return cached["result"] if cached["key"] == key else None


def store_cached(path, key, result):
    if key is None:
        return
    path.write_text(json.dumps({"key": key, "result": result}, indent=2) + "\n")


def execute_base(args, identity, request, media, out):
    cache = out / "cache.json"
    key = cache_key(identity, request)
    cached = None if args.fresh_base else load_cached(cache, key)
    if cached and all(
        (out / file).is_file() and digest(out / file) == sha256
        for files in cached["outputs"].values()
        for file, sha256 in files.items()
    ):
        outputs = {
            name: [out / file for file in files]
            for name, files in cached["outputs"].items()
        }
        return {**cached, "outputs": outputs, "cached": True}
    cache.unlink(missing_ok=True)
    result = execute(args.base, args, request, media, out)
    if "error" not in result:
        outputs = {
            name: {file.name: digest(file) for file in files}
            for name, files in result["outputs"].items()
        }
        stored = {
            "outputs": outputs,
            "seconds": result["seconds"],
            "peak": result["peak"],
        }
        store_cached(cache, key, stored)
    return result


def png_pixels(path):
    data = path.read_bytes()
    pos, chunks, header = 8, [], None
    while pos < len(data):
        length, kind = struct.unpack(">I4s", data[pos : pos + 8])
        body = data[pos + 8 : pos + 8 + length]
        if kind == b"IHDR":
            header = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            chunks.append(body)
        pos += 12 + length
    assert header is not None
    width, height, depth, color, _, _, interlace = header
    channels = {0: 1, 2: 3, 4: 2, 6: 4}[color]
    if depth != 8 or interlace:
        raise ValueError(f"{path}: unsupported PNG format")
    raw = zlib.decompress(b"".join(chunks))
    stride = width * channels
    pixels = bytearray(stride * height)
    previous = bytearray(stride)
    for y in range(height):
        kind = raw[y * (stride + 1)]
        line = bytearray(raw[y * (stride + 1) + 1 : (y + 1) * (stride + 1)])
        for x in range(stride):
            left = line[x - channels] if x >= channels else 0
            up = previous[x]
            corner = previous[x - channels] if x >= channels else 0
            if kind == 1:
                line[x] = (line[x] + left) & 255
            elif kind == 2:
                line[x] = (line[x] + up) & 255
            elif kind == 3:
                line[x] = (line[x] + (left + up) // 2) & 255
            elif kind == 4:
                p = left + up - corner
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - corner)
                line[x] = (
                    line[x]
                    + (left if pa <= pb and pa <= pc else up if pb <= pc else corner)
                ) & 255
        pixels[y * stride : (y + 1) * stride] = line
        previous = line
    return (width, height, channels), pixels


def psnr(a, b):
    shape_a, pixels_a = png_pixels(a)
    shape_b, pixels_b = png_pixels(b)
    if shape_a != shape_b:
        return None
    error = sum((x - y) ** 2 for x, y in zip(pixels_a, pixels_b)) / len(pixels_a)
    return math.inf if error == 0 else 10 * math.log10(255**2 / error)


def snr(a, b):
    def samples(path):
        with wave.open(str(path)) as reader:
            frames = reader.readframes(reader.getnframes())
            return (reader.getnchannels(), reader.getframerate()), struct.unpack(
                f"<{len(frames) // 2}h", frames
            )

    shape_a, base = samples(a)
    shape_b, head = samples(b)
    if shape_a != shape_b or len(base) != len(head):
        return None
    signal = sum(x * x for x in base)
    noise = sum((x - y) ** 2 for x, y in zip(base, head))
    return math.inf if noise == 0 else 10 * math.log10(max(signal, 1) / noise)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def transcripts(a, b):
    a, b = (json.loads(path.read_text(encoding="utf-8")) for path in (a, b))
    if a["text"] != b["text"]:
        return "text differs"
    if a["language"] != b["language"]:
        return f"language {a['language']} → {b['language']}"
    if [s["text"] for s in a["spans"]] != [s["text"] for s in b["spans"]]:
        return "spans differ"
    shift = max(
        (
            abs(x[key] - y[key])
            for x, y in zip(a["spans"], b["spans"])
            for key in ("start", "end")
        ),
        default=0,
    )
    return f"same text, spans shift up to {shift * 1000:.0f} ms"


def beats(a, b):
    a, b = (json.loads(path.read_text(encoding="utf-8")) for path in (a, b))
    keys = ("beats", "downbeats")
    counts = [f"{k} {len(a[k])} → {len(b[k])}" for k in keys if len(a[k]) != len(b[k])]
    if counts:
        return ", ".join(counts)
    shift = max((abs(x - y) for k in keys for x, y in zip(a[k], b[k])), default=0)
    return f"same counts, times shift up to {shift * 1000:.0f} ms"


def detections(a, b):
    a, b = (
        json.loads(path.read_text(encoding="utf-8"))["detections"] for path in (a, b)
    )
    if [d["label"] for d in a] != [d["label"] for d in b]:
        return f"labels differ ({len(a)} → {len(b)} detections)"
    shift = max(
        (abs(x["box"][k] - y["box"][k]) for x, y in zip(a, b) for k in x["box"]),
        default=0,
    )
    score = max((abs(x["score"] - y["score"]) for x, y in zip(a, b)), default=0)
    return f"same labels, boxes shift up to {shift} px, scores up to {score:.3g}"


def shots(a, b):
    a, b = (json.loads(path.read_text(encoding="utf-8"))["shots"] for path in (a, b))
    if len(a) != len(b):
        return f"{len(a)} → {len(b)} shots"
    shift = max(abs(x[k] - y[k]) for x, y in zip(a, b) for k in x)
    return f"same count, shift up to {shift} frames"


def tracks(a, b):
    a, b = (json.loads(path.read_text(encoding="utf-8"))["tracks"] for path in (a, b))
    frames = [
        [(t["id"], t["label"], [p["frame"] for p in t["boxes"]]) for t in x]
        for x in (a, b)
    ]
    if frames[0] != frames[1]:
        return f"{len(a)} → {len(b)} tracks, different objects or frames"
    pairs = [p for x, y in zip(a, b) for p in zip(x["boxes"], y["boxes"])]
    shift = max(
        (abs(x["box"][k] - y["box"][k]) for x, y in pairs for k in x["box"]), default=0
    )
    return f"same objects and frames, boxes shift up to {shift} px"


def poses(a, b):
    a, b = (json.loads(path.read_text(encoding="utf-8"))["poses"] for path in (a, b))
    if len(a) != len(b):
        return f"{len(a)} → {len(b)} people"
    counts = [[len(person["keypoints"]) for person in x] for x in (a, b)]
    if counts[0] != counts[1]:
        return f"{sum(counts[0])} → {sum(counts[1])} keypoints"
    pairs = [pair for x, y in zip(a, b) for pair in zip(x["keypoints"], y["keypoints"])]
    found = [(x, y) for x, y in pairs if min(x["score"], y["score"]) > 0]
    shift = max((abs(x[k] - y[k]) for x, y in found for k in ("x", "y")), default=0)
    score = max((abs(x["score"] - y["score"]) for x, y in pairs), default=0)
    return (
        f"same people, keypoints shift up to {shift:.3g} px, scores up to {score:.3g}"
    )


def faces(a, b):
    a, b = (json.loads(path.read_text(encoding="utf-8"))["faces"] for path in (a, b))
    if len(a) != len(b):
        return f"{len(a)} → {len(b)} faces"
    pairs = list(zip(a, b))
    box = max(
        (abs(x["box"][k] - y["box"][k]) for x, y in pairs for k in x["box"]), default=0
    )
    points = [p for x, y in pairs for p in zip(x["landmarks"], y["landmarks"])]
    shift = max((abs(x[k] - y[k]) for x, y in points for k in x), default=0)
    score = max((abs(x["score"] - y["score"]) for x, y in pairs), default=0)
    return f"same count, boxes shift up to {box} px, landmarks up to {shift:.3g} px, scores up to {score:.3g}"


def classes(a, b):
    a, b = (json.loads(path.read_text(encoding="utf-8"))["classes"] for path in (a, b))
    scores = [{c["label"]: c["score"] for c in x} for x in (a, b)]
    if scores[0].keys() != scores[1].keys():
        return "labels differ"
    shift = max(abs(scores[0][label] - scores[1][label]) for label in scores[0])
    top = "same top class" if a[0]["label"] == b[0]["label"] else "top class differs"
    return f"{top}, scores shift up to {shift:.3g}"


def trajectories(a, b):
    a, b = (
        [
            p
            for t in json.loads(path.read_text(encoding="utf-8"))["trajectories"]
            for p in t["positions"]
        ]
        for path in (a, b)
    )
    if len(a) != len(b):
        return f"{len(a)} → {len(b)} positions"
    seen = sum(x["visible"] != y["visible"] for x, y in zip(a, b))
    shift = max(abs(x[k] - y[k]) for x, y in zip(a, b) for k in ("x", "y"))
    return f"positions shift up to {shift:.3g} px, visibility differs in {seen} of {len(a)}"


def float_difference(a, b):
    if len(a) != len(b):
        return f"{len(a)} → {len(b)} values"
    finite, changed = [], 0
    for x, y in zip(a, b):
        if math.isfinite(x) and math.isfinite(y):
            finite.append(abs(x - y))
        elif not (math.isnan(x) and math.isnan(y)) and x != y:
            changed += 1
    difference = f"max |Δ| {max(finite, default=0):.3g}"
    if changed:
        difference += f", {changed} non-finite values differ"
    return difference


def rasters(a, b):
    values = [array.array("f", path.read_bytes()) for path in (a, b)]
    return float_difference(*values)


def numbers(a, b):
    def flatten(value):
        if isinstance(value, list):
            return [x for item in value for x in flatten(item)]
        return [value]

    values = [json.loads(path.read_text(encoding="utf-8")) for path in (a, b)]
    return float_difference(*(flatten(next(iter(v.values()))) for v in values))


def cameras(a, b):
    a, b = (json.loads(path.read_text(encoding="utf-8"))["cameras"] for path in (a, b))
    return ", ".join(
        f"{key} "
        + float_difference(
            *([v for c in x for row in c[key] for v in row] for x in (a, b))
        )
        for key in ("intrinsics", "extrinsics")
    )


def compare(base, head):
    if len(base) != len(head):
        return f"{len(base)} → {len(head)} items"
    if all(digest(a) == digest(b) for a, b in zip(base, head)):
        return "identical"
    if any(a.suffix != b.suffix for a, b in zip(base, head)):
        return f"{base[0].suffix[1:]} → {head[0].suffix[1:]}"
    if base[0].suffix == ".png":
        values = [psnr(a, b) for a, b in zip(base, head)]
        finite = [v for v in values if v is not None and math.isfinite(v)]
        if any(v is None for v in values):
            return "size differs"
        text = f"PSNR {min(finite):.1f} dB" if finite else "identical pixels"
        return text + (
            f" (mean {sum(finite) / len(finite):.1f})" if len(finite) > 1 else ""
        )
    if base[0].suffix == ".wav":
        value = snr(base[0], head[0])
        return "length differs" if value is None else f"SNR {value:.1f} dB"
    if base[0].suffix == ".json":
        if base[0].stem == "beats":
            return beats(base[0], head[0])
        if base[0].stem == "detections":
            return detections(base[0], head[0])
        if base[0].stem == "shots":
            return shots(base[0], head[0])
        if base[0].stem == "tracks":
            return tracks(base[0], head[0])
        if base[0].stem == "cameras":
            return cameras(base[0], head[0])
        if base[0].stem == "trajectories":
            return trajectories(base[0], head[0])
        if base[0].stem == "classes":
            return classes(base[0], head[0])
        if base[0].stem == "caption":
            return "text differs"
        if base[0].stem == "faces":
            return faces(base[0], head[0])
        if base[0].stem == "poses":
            return poses(base[0], head[0])
        if base[0].stem in ("intrinsics", "embedding"):
            return numbers(base[0], head[0])
        return transcripts(base[0], head[0])
    if base[0].suffix == ".f32":
        return rasters(base[0], head[0])
    sizes = lambda files: sum(path.stat().st_size for path in files)
    return f"bytes differ ({sizes(base)} → {sizes(head)} B)"


def environment(backend):
    if backend != "cuda":
        return backend
    query = subprocess.run(
        [
            "nvidia-smi",
            f"--id={cuda_gpu_id()}",
            "--query-gpu=name,driver_version",
            "--format=csv,noheader",
        ],
        capture_output=True,
        text=True,
    )
    header = subprocess.run(["nvidia-smi"], capture_output=True, text=True).stdout
    found = re.search(r"CUDA (?:UMD )?Version: (\S+)", header)
    cuda = found.group(1) if found else "?"
    name, driver = [part.strip() for part in query.stdout.splitlines()[0].split(",")]
    return f"{name}, driver {driver}, CUDA {cuda}"


def amount(value, unit=""):
    return (
        "—"
        if value is None
        else f"{value:.0f}{unit}"
        if unit == "s"
        else f"{value / 2**30:.1f}{unit}"
    )


def cross_engine(name, args, binaries, media, identity):
    first, second = (
        json.loads((ROOT / "cases" / (case + ".json")).read_text())
        for case in CROSS_ENGINES[name]
    )
    families = [case.split("/")[0] for case in CROSS_ENGINES[name]]
    files = [
        media[key]
        for key in sorted(
            {key for request in (first, second) for key in uploads(request["inputs"])}
        )
    ]
    peak_key = "deviceUsedBytes" if args.backend == "cuda" else "rssBytes"
    peak_label = "peak VRAM (device)" if args.backend == "cuda" else "peak RSS"
    rows = [
        f"### {name}",
        "",
        f"| build | job | SHA-256 vs fresh | free VRAM after drop | {peak_label} | fresh peak |",
        "|---|---|---|---|---|---|",
    ]
    failed = False
    for label, binary in binaries:
        out = args.out / name / label
        out.mkdir(parents=True, exist_ok=True)
        print(f"{name} {label}", flush=True)
        known = kinds(binary)
        unknown = [r["kind"] for r in (first, second) if r["kind"] not in known]
        if label == "base" and unknown:
            rows.append(f"| {label} | new ({', '.join(unknown)}) | — | — | — | — |")
            continue
        cache = out / "cache.json"
        key = cache_key(identity, first, second)
        result = None
        if label == "base" and not args.fresh_base:
            result = load_cached(cache, key)
        cached = result is not None
        if not cached:
            cache.unlink(missing_ok=True)
        try:
            result = result or compare_sessions(
                binary,
                args.backend,
                args.model_dir,
                first,
                second,
                files,
                out / "runs.json",
            )
        except FAILURES as error:
            (out / "failure.log").write_text(str(error))
            rows.append(
                f"| {label} | failed | [log]({name}/{label}/failure.log) | — | — | — |"
            )
            failed = True
            continue
        errors = mismatches(result)
        failed |= bool(errors)
        if label == "base" and not cached and not errors:
            store_cached(cache, key, result)
        if cached:
            label = "base (cached)"
        for phase, family, fresh in (
            ("switch", families[1], "fresh_switch"),
            ("restored", families[0], "fresh"),
        ):
            run = result[phase]
            free = next(
                (
                    int(match[1])
                    for line in run["vram"]
                    if (
                        match := re.search(r"^VRAM after_drop .*?freeBytes=(\d+)", line)
                    )
                ),
                None,
            )
            verdict = "differs" if phase in errors else "identical"
            peak = amount(run["peakMemory"].get(peak_key), " GiB")
            baseline = amount(result[fresh]["peakMemory"].get(peak_key), " GiB")
            rows.append(
                f"| {label} | {family} | {verdict} | {amount(free, ' GiB')} | {peak} | {baseline} |"
            )
        if errors:
            rows.append(f"| {label} | failed | {', '.join(errors)} | — | — | — |")
    return rows, failed


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True)
    parser.add_argument("--base-label", default="base")
    parser.add_argument("--head-label", default="head")
    parser.add_argument("--backend", required=True)
    parser.add_argument("--model-dir", action="append")
    parser.add_argument("--case", action="append", default=[])
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--reserve-mib", type=int, default=0)
    parser.add_argument(
        "--fresh-base", action="store_true", help="rerun the base's cached cases"
    )
    args = parser.parse_args()
    args.model_dir = args.model_dir or [MODEL_DIR]
    if args.reserve_mib < 0 or (args.reserve_mib and args.backend != "cuda"):
        parser.error(
            "--reserve-mib requires a nonnegative size and CUDA for nonzero sizes"
        )
    cases = select(args.case)
    with reserve_cuda_memory(args.reserve_mib * 1024**2):
        run_cases(args, cases)


def run_cases(args, cases):
    media = media_files()
    audio = audio_kinds()
    rows, failed = [], False
    sections, fractions = [], []
    binaries = [("base", args.base), ("head", args.head)]
    identity = base_identity(args)
    for name in cases:
        if name in CROSS_ENGINES:
            section, case_failed = cross_engine(name, args, binaries, media, identity)
            sections.extend(["", *section])
            failed |= case_failed
            continue
        path = ROOT / "cases" / (name + ".json")
        request = json.loads(path.read_text())
        runs = {}
        for label, binary in binaries:
            print(f"{name} {label}", flush=True)
            out = args.out / name / label
            if label == "base":
                runs[label] = execute_base(args, identity, request, media, out)
            else:
                runs[label] = execute(binary, args, request, media, out)
        base_error = runs["base"].get("error", {})
        group, _, key = (base_error.get("field") or "").partition(".")
        new = "error" not in runs["head"] and (
            base_error.get("code") == "UNSUPPORTED"
            or (
                base_error.get("code") == "INPUT_INVALID"
                and group == "inputs"
                and key in request.get(group, {})
            )
        )
        errors = [
            f"{label}: {run['error']['message']}"
            for label, run in runs.items()
            if "error" in run and not (new and label == "base")
        ]
        if errors:
            failed = True
            rows.append(f"| {name} | — | failed ({'; '.join(errors)}) | | |")
            (args.out / name).mkdir(parents=True, exist_ok=True)
            for label, run in runs.items():
                if "log" in run:
                    (args.out / name / f"{label}.log").write_text(run["log"])
            continue
        base, head = runs["base"], runs["head"]
        problems = fraction_problems(head["timeline"], request["kind"] in audio)
        if problems:
            fractions.append(f"| {name} | {'; '.join(problems)} |")
        if new:
            rows.append(
                f"| {name} | {', '.join(head['outputs'])} | new in {args.head_label} "
                f"| {amount(head['seconds'], 's')} | {amount(head['peak'], ' GiB')} |"
            )
            continue
        names = [
            *base["outputs"],
            *(output for output in head["outputs"] if output not in base["outputs"]),
        ]
        for i, output in enumerate(names):
            result = compare(
                base["outputs"].get(output, []), head["outputs"].get(output, [])
            )
            time_cell = (
                f"{amount(base['seconds'], 's')}{' (cached)' if base.get('cached') else ''}"
                f" → {amount(head['seconds'], 's')}"
                if i == 0
                else ""
            )
            memory_cell = (
                f"{amount(base['peak'], ' GiB')} → {amount(head['peak'], ' GiB')}"
                if i == 0
                else ""
            )
            rows.append(
                f"| {name if i == 0 else ''} | {output} | {result} | {time_cell} | {memory_cell} |"
            )
    label = "peak VRAM (device)" if args.backend == "cuda" else "peak RSS"
    report = [f"{args.base_label} → {args.head_label}, {environment(args.backend)}"]
    if args.reserve_mib:
        report.append(f"Reserved CUDA memory: {args.reserve_mib} MiB")
    if rows:
        report.extend(
            [
                "",
                f"| case | output | {args.base_label} → {args.head_label} | time | {label} |",
                "|---|---|---|---|---|",
                *rows,
            ]
        )
    if fractions:
        report.extend(
            [
                "",
                f"Fraction of {args.head_label}:",
                "",
                "| case | problem |",
                "|---|---|",
                *fractions,
            ]
        )
    report.extend(sections)
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "report.md").write_text("\n".join(report) + "\n")
    print("\n".join(report))
    raise SystemExit(1 if failed else 0)


if __name__ == "__main__":
    main()
