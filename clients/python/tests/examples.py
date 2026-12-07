"""The Python examples of LIBRARY_API.md, with their files in `directory`."""

from __future__ import annotations

import os
import signal
from typing import Any

import ggen


def run(options: dict[str, Any], directory: str) -> None:
    def at(name: str) -> str:
        return os.path.join(directory, name)

    with ggen.open(**options) as g:
        result = g.generate(
            "krea2/image.generate",
            inputs={"prompt": "A white ceramic teapot.", "width": 1280, "height": 720},
            params={"seed": 1234567},
        )
        result.image.save(at("teapot.png"))

        speech = g.generate(
            "qwen3_tts/audio.speech",
            inputs={"prompt": "How are you today?", "audios": [at("voice.wav")], "referenceText": "Good morning."},
        )
        speech.audio.save(at("speech.wav"))

        job = g.submit(
            "ltx2/video.generate",
            inputs={"prompt": "Steam rises from the spout.", "images": [at("teapot.png")], "width": 768, "height": 448},
            on_progress=lambda p: print(p.status, p.stage, p.completed, p.total),
        )
        signal.signal(signal.SIGINT, lambda *_: job.cancel())
        job.result().video.save(at("teapot.webm"))


async def run_async(options: dict[str, Any], directory: str) -> None:
    def at(name: str) -> str:
        return os.path.join(directory, name)

    async with ggen.open_async(**options) as g:
        result = await g.generate(
            "krea2/image.generate",
            inputs={"prompt": "A white ceramic teapot.", "width": 1280, "height": 720},
            params={"seed": 1234567},
        )
        await result.image.save_async(at("teapot.png"))

        steam = await g.generate(
            "ltx2/video.generate",
            inputs={"prompt": "Steam rises from the spout.", "images": [at("teapot.png")], "width": 768, "height": 448},
            on_progress=lambda p: print(p.status, p.stage, p.completed, p.total),
        )
        await steam.video.save_async(at("teapot.webm"))
