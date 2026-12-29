"""Checked by mypy, never run: the types a caller sees."""

from __future__ import annotations

import concurrent.futures
import contextlib
from typing import Literal, assert_type

import ggen


def sync(g: ggen.GGen, chosen: ggen.VideoFormats | ggen.VideoFramesFormats) -> None:
    image = g.run("krea2/image.generate", inputs={"prompt": "x", "width": 256, "height": 256})
    assert_type(image, ggen.Krea2ImageGenerateResult)
    assert_type(image.image, ggen.Image)
    assert_type(image.image.width, int)

    video = g.run("ltx2/video.generate", inputs={"prompt": "x", "width": 64, "height": 64})
    assert_type(video.video, ggen.Video)
    assert_type(video, ggen.Ltx2VideoGenerateResult)
    frames = g.run("ltx2/video.generate", inputs={"prompt": "x", "width": 64, "height": 64}, formats={"images": "png"})
    assert_type(frames, ggen.Ltx2VideoGenerateFramesResult)
    assert_type(frames.frames, ggen.Images)
    frame = g.run(
        "ltx2/video.generate", inputs={"prompt": "x", "width": 64, "height": 64}, formats={"image": "png", "frame": 3}
    )
    assert_type(frame, ggen.Ltx2VideoGenerateFrameResult)
    assert_type(frame.image, ggen.Image)
    clip: ggen.Ltx2VideoGenerateInputs = {"prompt": "x", "width": 64, "height": 64}
    beside = g.run("ltx2/video.generate", inputs=clip, formats={"video": "webm", "frames": [0, -1]})
    assert_type(beside, ggen.Ltx2VideoGenerateVideoFramesResult)
    assert_type((beside.video, beside.frames), tuple[ggen.Video, ggen.Images])
    audio = g.run("ltx2/video.generate", inputs=clip, formats={"audio": "wav"})
    assert_type(audio, ggen.Ltx2VideoGenerateAudioResult)
    assert_type(audio.audio, ggen.Audio)
    values = g.run(
        "video_depth_anything/video.geometry", inputs={"videos": [{"path": "clip.webm"}]}, formats={"raster": "f32"}
    )
    assert_type(values.depth, ggen.Raster)
    named = g.run("sam3_1/video.segment", inputs={"videos": [{"path": "clip.webm"}], "prompt": "cup"})
    assert_type((named.video, named.tracks), tuple[ggen.Video, ggen.Tracks])
    webm = g.run("ltx2/video.generate", inputs=clip, formats={"video": "webm"})
    assert_type(webm, ggen.Ltx2VideoGenerateResult)
    either = g.run("ltx2/video.generate", inputs={"prompt": "x", "width": 64, "height": 64}, formats=chosen)
    assert_type(
        either,
        ggen.Ltx2VideoGenerateResult
        | ggen.Ltx2VideoGenerateVideoFramesResult
        | ggen.Ltx2VideoGenerateFramesResult
        | ggen.Ltx2VideoGenerateFrameResult
        | ggen.Ltx2VideoGenerateAudioResult,
    )
    png = g.run("krea2/image.generate", inputs={"prompt": "x", "width": 1, "height": 1}, formats={"image": "png"})
    assert_type(png, ggen.Krea2ImageGenerateResult)

    job = g.submit("qwen3_tts/audio.speech", inputs={"prompt": "x", "references": [{"audio": "voice.wav"}]})
    assert_type(job, ggen.Job[ggen.Qwen3TtsAudioSpeechResult])
    with contextlib.suppress(concurrent.futures.CancelledError):
        assert_type(job.result().audio.sample_rate, int)

    transcript = g.run("qwen3_asr/audio.transcribe", inputs={"audios": ["speech.wav"]}, params={"language": "ja"})
    assert_type(transcript.transcript, ggen.Transcript)
    content = transcript.transcript.parse()
    assert_type(content, ggen.TranscriptContent)
    assert_type(content.language, str | None)
    assert_type(content.spans[0], ggen.TranscriptSpan)
    assert_type(content.spans[0].start, float)

    beats = g.run("beat_this/audio.beats", inputs={"audios": ["song.wav"]})
    assert_type(beats.beats, ggen.Beats)
    assert_type(beats.beats.parse(), ggen.BeatsContent)
    assert_type(beats.beats.parse().downbeats[0], float)

    estimate = g.run("moge3/image.geometry", inputs={"images": ["photo.png"]}, formats={"raster": "f32"})
    assert_type(estimate.depth, ggen.Raster)
    assert_type(estimate.depth.byte_order, Literal["little"])
    assert_type(estimate.intrinsics.parse().matrix[0][0], float)
    embedded = g.run("siglip2/image.embed", inputs={"images": ["photo.png"]})
    assert_type(embedded.embedding.parse(), ggen.EmbeddingContent)
    points: list[ggen.Point] = [{"x": 1, "y": 2}, {"x": 3, "y": 4, "foreground": False}]
    box: ggen.Box = {"x0": 0, "y0": 0, "x1": 8, "y1": 8}
    segment = g.run("sam/image.segment", inputs={"images": ["photo.png"]}, params={"points": points, "box": box})
    assert_type(segment, ggen.SamImageSegmentResult)
    detected = g.run("rf_detr/image.detect", inputs={"images": ["photo.png"]}, params={"scoreThreshold": 0.3})
    detection = detected.detections.parse().detections[0]
    assert_type(detection, ggen.Detection)
    assert_type(detection.label, str)
    g.run("sam/image.segment", inputs={"images": ["photo.png"]}, params={"box": detection.box})
    cut = g.run("transnet2/video.shots", inputs={"videos": ["clip.webm"]}).shots.parse()
    assert_type(cut.fps, float)
    assert_type(cut.shots[0], ggen.Shot)
    followed = g.run("rf_detr/video.track", inputs={"videos": ["clip.webm"]}).tracks.parse()
    assert_type(followed.tracks[0], ggen.ObjectTrack)
    assert_type(followed.tracks[0].boxes[0], ggen.TrackedBox)
    posed = g.run("rtmw/image.pose", inputs={"images": ["photo.png"]}, params={"boxes": [detection.box]})
    assert_type(posed.image, ggen.Image)
    assert_type(posed.poses.parse().poses[0].keypoints[0], ggen.Keypoint)
    face = g.run("yunet/image.detect_face", inputs={"images": ["photo.png"]}).faces.parse().faces[0]
    assert_type(face, ggen.Face)
    assert_type(face.landmarks[0], ggen.Landmark)
    assert_type(g.run("git/image.caption", inputs={"images": ["photo.png"]}).caption.parse().text, str)
    classified = g.run("videomae/video.classify", inputs={"videos": ["clip.webm"]}).classes.parse()
    assert_type(classified.classes[0], ggen.ClassScore)
    moved = g.run("cotracker3/video.track_points", inputs={"videos": ["clip.webm"], "points": points})
    assert_type(moved.trajectories.parse().trajectories[0], ggen.Trajectory)
    assert_type(moved.trajectories.parse().trajectories[0].positions[0], ggen.TrackedPoint)
    scene = g.run("depth_anything3:video/video.reconstruct", inputs={"videos": ["clip.webm"]})
    assert_type(scene.points, ggen.Raster)
    assert_type(scene.cameras.parse().cameras[0].extrinsics[0][3], float)
    g.run("sam/image.segment", inputs={"images": ["photo.png"]}, params={"box": {"x0": 0, "y0": 0}})  # type: ignore[call-overload]

    g.run("krea2/image.generate", inputs={"prompt": "x", "width": "256", "height": 256})  # type: ignore[call-overload]
    g.run("krea2/image.generate", inputs={"prompt": "x"})  # type: ignore[call-overload]
    g.run("krea2/image.generate", inputs={"prompt": "x", "width": 1, "height": 1}, params={"seeds": 1})  # type: ignore[call-overload]
    g.run("krea2/image.generate", inputs={"prompt": "x", "width": 1, "height": 1}, formats={"audio": "wav"})  # type: ignore[call-overload]
    g.run("ltx2/video.generate", inputs=clip, formats={"video": "png"})  # type: ignore[call-overload]
    g.run("ltx2/video.generate", inputs=clip, formats={"images": "png", "audio": "wav"})  # type: ignore[call-overload]
    g.run("ltx2/video.generate", inputs=clip, formats={"image": "png"})  # type: ignore[call-overload]
    g.run("ltx2/video.generate", inputs=clip, formats={"images": "png", "frame": 1})  # type: ignore[call-overload]
    one: ggen.VideoFrameFormats = {"image": "png", "frame": 3}
    every: ggen.VideoFramesFormats = one  # type: ignore[assignment]
    g.run("ltx2/video.generate", inputs=clip, formats={"video": "webm", "frame": 1})  # type: ignore[call-overload]
    g.run("minimax_h3:ref2va/image.generate", inputs={"prompt": "x", "width": 1, "height": 1})  # type: ignore[call-overload]
    del every
    g.run("no/such.kind", inputs={})  # type: ignore[call-overload]


def frames(g: ggen.GGen) -> None:
    g.run("seedvr2/video.upscale", inputs={"videos": [{"frames": ["0.png"], "fps": 29.97}]})
    videos: list[ggen.VideoInput] = [{"frames": ["0.png"], "fps": 29.97}]
    g.run("minimax_h3:ref2va/video.generate", inputs={"prompt": "x", "width": 64, "height": 64, "videos": videos})


async def asynchronous(g: ggen.AsyncGGen) -> None:
    speech = await g.run("qwen3_tts/audio.speech", inputs={"prompt": "x", "references": [{"audio": "voice.wav"}]})
    assert_type(speech, ggen.Qwen3TtsAudioSpeechResult)
    assert_type(await speech.audio.save_async("speech.wav"), str)
    heard = await g.run("cohere_asr2/audio.transcribe", inputs={"audios": ["speech.wav"]})
    assert_type(await heard.transcript.parse_async(), ggen.TranscriptContent)
    analyzed = await g.run("beat_this/audio.beats", inputs={"audios": ["song.wav"]})
    assert_type(await analyzed.beats.parse_async(), ggen.BeatsContent)
    embedded = await g.run("siglip2/image.embed", inputs={"images": ["photo.png"]})
    assert_type(await embedded.embedding.parse_async(), ggen.EmbeddingContent)
    detected = await g.run("rf_detr/image.detect", inputs={"images": ["photo.png"]})
    assert_type(await detected.detections.parse_async(), ggen.DetectionsContent)
    cut = await g.run("transnet2/video.shots", inputs={"videos": ["clip.webm"]})
    assert_type(await cut.shots.parse_async(), ggen.ShotsContent)
    followed = await g.run("rf_detr/video.track", inputs={"videos": ["clip.webm"]})
    assert_type(await followed.tracks.parse_async(), ggen.TracksContent)
    posed = await g.run("rtmw/image.pose", inputs={"images": ["photo.png"]})
    assert_type(await posed.poses.parse_async(), ggen.PosesContent)
    seen = await g.run("yunet/image.detect_face", inputs={"images": ["photo.png"]})
    assert_type(await seen.faces.parse_async(), ggen.FacesContent)
    captioned = await g.run("git:vatex/video.caption", inputs={"videos": ["clip.webm"]})
    assert_type(await captioned.caption.parse_async(), ggen.CaptionContent)
    sorted_out = await g.run("videomae/video.classify", inputs={"videos": ["clip.webm"]})
    assert_type(await sorted_out.classes.parse_async(), ggen.ClassesContent)
    moved = await g.run("cotracker3/video.track_points", inputs={"videos": ["clip.webm"], "points": [{"x": 1, "y": 2}]})
    assert_type(await moved.trajectories.parse_async(), ggen.TrajectoriesContent)
    scene = await g.run("depth_anything3:video/video.reconstruct", inputs={"videos": ["clip.webm"]})
    assert_type(await scene.cameras.parse_async(), ggen.CamerasContent)
    async with ggen.open_async() as opened:
        assert_type(opened, ggen.AsyncGGen)
    assert_type(await ggen.open_async(), ggen.AsyncGGen)


def bundle() -> None:
    def on_progress(kind: ggen.Kind, progress: ggen.Progress) -> None:
        assert_type(progress.fraction, float | None)

    platform: ggen.Platform = "windows-x86_64"
    ggen.bundle(
        models=["krea2/image.generate", {"kind": "flux3/image.generate", "components": {"vae": {"file": "vae.gguf"}}}],
        platform=platform,
        backends=["vulkan", "cpu"],
        binary_dir="dist/ggen",
        model_dir="dist/models",
        verify=True,
        on_progress=on_progress,
    )


def fetch(g: ggen.GGen) -> None:
    g.fetch("krea2/image.generate", components={"diffusionModel": {"file": "k.gguf", "loras": [{"file": "l.gguf"}]}})
    g.fetch("stable_audio/audio.generate", components={"model": {"file": "s.gguf"}})
    g.fetch("krea2/image.generate", verify=True)
    g.fetch("krea2/image.generate", components={"lora": {}})  # type: ignore[call-overload]
    assert_type(g.submit_fetch("krea2/image.generate"), ggen.Job[None])


def serve() -> None:
    with ggen.serve(backend="cpu", host="0.0.0.0", port=0, api_key="k") as server:
        assert_type(server, ggen.Server)
        assert_type(server.url, str)
        assert_type(server.port, int)
    server.wait(timeout=1)


async def serve_async() -> None:
    async with ggen.serve_async(backend="cpu", host="0.0.0.0", port=0, api_key="k") as server:
        assert_type(server, ggen.AsyncServer)
        assert_type(server.url, str)
    assert_type(await ggen.serve_async(), ggen.AsyncServer)
    await server.wait()


def runpod() -> None:
    def on_provision(p: ggen.Provision) -> None:
        assert_type(p.elapsed_ms, int)

    with ggen.open(runpod=ggen.Runpod(gpu="NVIDIA A40", name="app"), api_key="k", on_provision=on_provision) as g:
        assert_type(g, ggen.GGen)
    assert_type(ggen.instances(runpod_api_key="k"), list[ggen.Instance])
    assert_type(ggen.instances()[0].url, str)
    assert_type(ggen.stop_instances(names=["app"], force=True)[0].jobs, int | None)
    ggen.open(runpod=ggen.Runpod(gpu=["A"], container_disk="20"))  # type: ignore[arg-type]
