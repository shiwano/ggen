"""Renders a job's outputs as the small files shown in docs/operations/. Needs ffmpeg."""

import array
import json
import math
import shutil
import subprocess
import tempfile
from pathlib import Path

MAX_BYTES = 300_000
COLORS = ("red", "deepskyblue", "lime", "orange", "magenta", "yellow", "cyan", "white")
STILL = "scale='min(1024,iw)':'min(1024,ih)':force_original_aspect_ratio=decrease:flags=lanczos"
ANIMATIONS = (
    (480, 12, 70),
    (480, 12, 45),
    (400, 12, 35),
    (320, 12, 30),
    (320, 8, 20),
    (240, 8, 15),
)


def ffmpeg(*args, data=None):
    command = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", *map(str, args)]
    if data is None:
        subprocess.run(command, stdin=subprocess.DEVNULL, check=True)
    else:
        subprocess.run(command, input=data, check=True)


def fitting(target, attempts):
    """Writes `target` with the first of the arguments to ffmpeg that keep it small."""
    for arguments, data in attempts:
        ffmpeg(*arguments, target, data=data)
        if target.stat().st_size <= MAX_BYTES:
            return target.name
    raise RuntimeError(f"{target.name} does not fit {MAX_BYTES} bytes")


def still(origin, target, filters=STILL, data=None):
    return fitting(
        target,
        [
            (
                [
                    *origin,
                    "-vf",
                    filters,
                    "-frames:v",
                    1,
                    "-c:v",
                    "libwebp",
                    "-quality",
                    quality,
                ],
                data,
            )
            for quality in (85, 75, 60, 40)
        ],
    )


def animation(path, target, filters=()):
    return fitting(
        target,
        [
            (
                [
                    *("-i", path, "-an", "-vf"),
                    ",".join(
                        [
                            *filters,
                            f"fps={fps}",
                            f"scale='min({width},iw)':-2:flags=lanczos",
                        ]
                    ),
                    *("-c:v", "libwebp_anim", "-quality", quality, "-loop", 0),
                ],
                None,
            )
            for width, fps, quality in ANIMATIONS
        ],
    )


def video(path, target):
    encode = ("-c:v", "libvpx-vp9", "-b:v", 0, "-row-mt", 1, "-c:a", "libopus")
    return fitting(
        target,
        [
            (["-i", path, *encode, "-b:a", "64k", "-crf", quality], None)
            for quality in (30, 36, 42, 48, 54, 60)
        ],
    )


def sound(path, target):
    return fitting(
        target,
        [
            (["-i", path, "-vn", "-c:a", "libmp3lame", "-b:a", rate], None)
            for rate in ("128k", "96k", "64k", "48k")
        ],
    )


def waveform(path, target):
    """Draws the sound of `path` on one scale for every file, so that they compare."""
    filters = (
        "aformat=channel_layouts=mono,showwavespic=s=640x160:colors=0x4493f8:scale=sqrt"
    )
    encode = ("-frames:v", 1, "-c:v", "libwebp", "-lossless", 1)
    return fitting(target, [(["-i", path, "-filter_complex", filters, *encode], None)])


def raster(path, output, target):
    values = array.array("f")
    values.frombytes(path.read_bytes())
    if output["channels"] == 3:
        low, high, pixel_format = -1, 1, "rgb24"
    else:
        finite = sorted(value for value in values if math.isfinite(value))
        margin = len(finite) // 50
        low, high, pixel_format = finite[margin], finite[-margin - 1], "gray"
    scale = 255 / ((high - low) or 1)
    pixels = bytes(
        max(0, min(255, round((value - low) * scale))) if math.isfinite(value) else 0
        for value in values
    )
    size = f"{output['width']}x{output['height']}"
    origin = ["-f", "rawvideo", "-pix_fmt", pixel_format, "-s", size, "-i", "-"]
    if "count" not in output:
        return still(origin, target, data=pixels)
    with tempfile.TemporaryDirectory() as temporary:
        frames = Path(temporary) / "frames.mkv"
        ffmpeg("-r", output["fps"], *origin, "-c:v", "ffv1", frames, data=pixels)
        return animation(frames, target)


def drawbox(box, index, enable=""):
    return (
        f"drawbox=x={box['x0']}:y={box['y0']}"
        f":w={box['x1'] - box['x0']}:h={box['y1'] - box['y0']}"
        f":color={COLORS[index % len(COLORS)]}:t=3{enable}"
    )


def around(point, radius=6):
    x, y = round(point["x"]), round(point["y"])
    return {"x0": x - radius, "y0": y - radius, "x1": x + radius, "y1": y + radius}


def rounded(value):
    if isinstance(value, float):
        return round(value, 4)
    if isinstance(value, list):
        return [rounded(item) for item in value]
    if isinstance(value, dict):
        return {key: rounded(item) for key, item in value.items()}
    return value


def boxes(kind, value, request, target, media):
    """The input with the boxes of `value` drawn on it."""
    if kind in ("detections", "faces"):
        drawn = [drawbox(item["box"], i) for i, item in enumerate(value[kind])]
        if drawn:
            image = media[request["inputs"]["images"][0]["upload"]]
            yield still(["-i", image], target / "boxes.webp", ",".join([*drawn, STILL]))
    elif kind == "trajectories":
        drawn = [
            drawbox(around(place), i, f":enable='eq(n,{frame})'")
            for i, trajectory in enumerate(value["trajectories"])
            for frame, place in enumerate(trajectory["positions"])
            if place["visible"]
        ]
        if drawn:
            video = media[request["inputs"]["videos"][0]["upload"]]
            yield animation(video, target / "boxes.webp", drawn)
    elif kind == "tracks":
        drawn = [
            drawbox(box.get("box", box), i, f":enable='eq(n,{box['frame']})'")
            for i, track in enumerate(value["tracks"])
            for box in track["boxes"]
        ]
        if drawn:
            video = media[request["inputs"]["videos"][0]["upload"]]
            yield animation(video, target / "boxes.webp", drawn)


def previews(media, target):
    """Adds the missing previews of the input videos and sounds, which GitHub does not play."""
    target.mkdir(exist_ok=True)
    for path in media.iterdir():
        preview = target / f"{path.stem}.webp"
        draw = {".webm": animation, ".wav": waveform}.get(path.suffix)
        if draw and not preview.exists():
            with tempfile.TemporaryDirectory() as temporary:
                draw(path, Path(temporary) / preview.name)
                shutil.copyfile(Path(temporary) / preview.name, preview)


def render(raw, target, media):
    """Replaces the outputs in `target` with those of the first job recorded in `raw`."""
    request = json.loads((target / "request.json").read_bytes())
    job = json.loads((raw / "run-0.json").read_bytes())
    with tempfile.TemporaryDirectory() as temporary:
        rendered = Path(temporary)
        files = render_outputs(raw, job, request, rendered, media)
        for path in target.iterdir():
            if path.name != "request.json":
                path.unlink()
        for name in files:
            shutil.copyfile(rendered / name, target / name)
    return files


def render_outputs(raw, job, request, target, media):
    files = []
    for output in job["outputs"]:
        name, kind = output["name"], output["type"]
        if kind == "images":
            for index in range(min(len(output["items"]), 3)):
                path = raw / f"{name}-{index}.png"
                files.append(still(["-i", path], target / f"{name}-{index}.webp"))
            continue
        path = next(path for path in raw.iterdir() if path.stem == name)
        if kind == "image":
            files.append(still(["-i", path], target / f"{name}.webp"))
        elif kind == "audio":
            files.append(sound(path, target / f"{name}.mp3"))
            files.append(waveform(target / f"{name}.mp3", target / f"{name}.webp"))
        elif kind == "video":
            files.append(animation(path, target / f"{name}.webp"))
            files.append(video(path, target / f"{name}.webm"))
        elif kind == "raster":
            if name != "points":
                files.append(raster(path, output, target / f"{name}.webp"))
        else:
            value = json.loads(path.read_bytes())
            files.extend(boxes(kind, value, request, target, media))
            result = target / f"{name}.json"
            text = json.dumps(rounded(value), ensure_ascii=False) + "\n"
            result.write_text(text, encoding="utf-8", newline="\n")
            files.append(result.name)
    return sorted(files)
