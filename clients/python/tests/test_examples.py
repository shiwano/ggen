from __future__ import annotations

import asyncio
import os
import shutil
import signal
from typing import Any

import ggen
from tests import examples, support


def test_the_library_api_examples_run() -> None:
    bin_dir, models, directory = support.binary_dir(), support.temp("models"), support.temp("examples")
    shutil.copy(os.path.join(support.MEDIA, "voice.wav"), directory)
    options: dict[str, Any] = {"binary_dir": bin_dir, "model_dir": models, "backend": "cpu", "engine": "fake"}
    previous = signal.getsignal(signal.SIGINT)
    try:
        examples.run(options, directory)
        for name in ("teapot.png", "speech.wav", "teapot.webm"):
            assert os.path.getsize(os.path.join(directory, name)), name
        for name in ("teapot.png", "teapot.webm"):
            os.remove(os.path.join(directory, name))
        asyncio.run(examples.run_async(options, directory))
        for name in ("teapot.png", "teapot.webm"):
            assert os.path.getsize(os.path.join(directory, name)), name
        with ggen.open(**options) as g:
            result = g.generate(
                "ltx2/video.generate",
                inputs={"prompt": "Steam.", "width": 64, "height": 64},
                params={"length": 9},
                formats={"video": "png", "audio": "ogg"},
            )
        assert len(result.frames.items) == 9
        assert result.audio.media_type == "audio/ogg"
    finally:
        signal.signal(signal.SIGINT, previous)
        support.remove(bin_dir, models, directory)
