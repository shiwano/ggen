from __future__ import annotations

import asyncio
import http.server
import os
import sys
import threading
import time
from collections.abc import Iterator
from typing import Any

import pytest

import ggen
from ggen import _binary, _resolver
from tests import support

IMAGE: Any = {"prompt": "A white ceramic teapot.", "width": 256, "height": 256}
RAIN: Any = {"prompt": "Rain."}


@pytest.fixture
def options() -> Iterator[dict[str, Any]]:
    created = (support.binary_dir(), support.temp("models"))
    yield {"binary_dir": created[0], "model_dir": created[1], "backend": "cpu", "engine": "fake"}
    support.remove(*created)


def test_open_async_is_awaited_or_entered(options: dict[str, Any]) -> None:
    async def main() -> None:
        g = await ggen.open_async(**options)
        assert (await g.generate("krea2/image.generate", inputs=IMAGE)).image.width == 256
        await g.close()
        assert g.closed
        async with ggen.open_async(**options) as entered:
            assert entered.backend == "cpu"
            entered_session = entered
        assert entered_session.closed

    asyncio.run(main())


def test_serve_async_is_awaited_or_entered_and_relays(options: dict[str, Any]) -> None:
    async def main() -> None:
        server = await ggen.serve_async(**options, host="0.0.0.0", api_key="secret")
        assert server.url == f"http://127.0.0.1:{server.port}"
        relay = {"binary_dir": options["binary_dir"], "url": server.url, "api_key": "secret"}
        async with ggen.open_async(**relay) as g:
            assert (await g.generate("krea2/image.generate", inputs=IMAGE)).image.height == 256
        await server.close()
        await server.wait()
        async with ggen.serve_async(**options) as entered:
            assert entered.backend == "cpu"
            pid = entered.pid
        await entered.wait()
        with pytest.raises(ProcessLookupError):
            os.kill(pid, 0)

    asyncio.run(main())


def test_a_server_that_fails_to_start_raises_from_serve_async(options: dict[str, Any]) -> None:
    async def main() -> None:
        with pytest.raises(ggen.GGenError) as raised:
            await ggen.serve_async(**options, host="localhost")
        assert raised.value.code == "PROCESS_EXITED"

    asyncio.run(main())


def test_jobs_run_concurrently_and_callbacks_run_on_the_loop(options: dict[str, Any]) -> None:
    async def main() -> None:
        loop_thread = threading.current_thread()
        threads: set[threading.Thread] = set()
        seen: list[ggen.Progress] = []

        def on_progress(p: ggen.Progress) -> None:
            threads.add(threading.current_thread())
            seen.append(p)

        async with ggen.open_async(**options) as g:
            image, speech = await asyncio.gather(
                g.generate("krea2/image.generate", inputs=IMAGE, params={"steps": 40}, on_progress=on_progress),
                g.generate(
                    "qwen3_tts/audio.speech",
                    inputs={"prompt": "Hello.", "audios": [os.path.join(support.MEDIA, "voice.wav")]},
                ),
            )
        assert image.image.width == 256
        assert speech.audio.channels == 1
        assert threads == {loop_thread}
        assert any(p.status == "running" and p.fraction is not None for p in seen)

    asyncio.run(main())


def test_a_cancelled_task_cancels_its_job(options: dict[str, Any]) -> None:
    async def main() -> None:
        async with ggen.open_async(**options) as g:
            running = asyncio.Event()

            def on_progress(p: ggen.Progress) -> None:
                if p.fraction is not None:
                    running.set()

            task = asyncio.create_task(
                g.generate(
                    "stable_audio/audio.generate",
                    inputs=RAIN,
                    params={"steps": 1000},
                    id="cancelled",
                    on_progress=on_progress,
                )
            )
            await running.wait()
            task.cancel()
            with pytest.raises(asyncio.CancelledError):
                await task
            deadline = time.monotonic() + 10
            while True:
                try:
                    await g.generate("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000}, id="cancelled")
                except ggen.GGenError as e:
                    assert e.code == "JOB_CONFLICT" and time.monotonic() < deadline
                    await asyncio.sleep(0.05)
                except asyncio.CancelledError:
                    break
            assert (await g.generate("krea2/image.generate", inputs=IMAGE)).image

    asyncio.run(main())


def test_a_timeout_cancels_the_job(options: dict[str, Any]) -> None:
    async def main() -> None:
        async with ggen.open_async(**options) as g:
            with pytest.raises(TimeoutError):
                async with asyncio.timeout(0.2):
                    await g.generate("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000})
            assert (await g.generate("krea2/image.generate", inputs=IMAGE)).image

    asyncio.run(main())


def test_close_cancels_running_jobs(options: dict[str, Any]) -> None:
    async def main() -> None:
        g = await ggen.open_async(**options)
        task = asyncio.create_task(g.generate("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000}))
        await asyncio.sleep(0.1)
        await g.close()
        with pytest.raises(asyncio.CancelledError):
            await task
        with pytest.raises(ggen.GGenError):
            await g.health()

    asyncio.run(main())


def test_a_callback_that_raises_fails_only_its_own_job(options: dict[str, Any]) -> None:
    class Raised(Exception):
        pass

    def on_progress(p: ggen.Progress) -> None:
        if p.fraction is not None:
            raise Raised("callback")

    async def main() -> None:
        async with ggen.open_async(**options) as g:
            with pytest.raises(Raised):
                await g.generate(
                    "stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000}, on_progress=on_progress
                )
            assert (await g.generate("krea2/image.generate", inputs=IMAGE)).image

    asyncio.run(main())


def test_a_callback_that_raises_stop_iteration_fails_its_job(options: dict[str, Any]) -> None:
    def on_progress(p: ggen.Progress) -> None:
        raise StopIteration

    async def main() -> None:
        async with ggen.open_async(**options) as g:
            with pytest.raises(RuntimeError) as raised:
                await asyncio.wait_for(g.generate("krea2/image.generate", inputs=IMAGE, on_progress=on_progress), 10)
            assert isinstance(raised.value.__cause__, StopIteration)

    asyncio.run(main())


def test_outputs_are_read_and_saved_without_blocking_the_loop(options: dict[str, Any]) -> None:
    out = support.temp("out")

    async def main() -> None:
        async with ggen.open_async(**options) as g:
            result = await g.generate("krea2/image.generate", inputs=IMAGE)
            data = await result.image.read_async()
            assert len(data) == result.image.size
            saved = await result.image.save_async(os.path.join(out, "teapot.png"))
            assert result.image.file == saved
            await g.fetch("krea2/image.generate")
            assert (await g.health())["loaded"]["family"] == "krea2"

    try:
        asyncio.run(main())
    finally:
        support.remove(out)


def test_a_cancelled_open_stops_the_download(monkeypatch: pytest.MonkeyPatch) -> None:
    requested = threading.Event()

    class Stalled(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            requested.set()
            threading.Event().wait(30)

        def log_message(self, format: str, *args: Any) -> None:
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Stalled)
    server.daemon_threads = True
    threading.Thread(target=server.serve_forever, daemon=True).start()
    monkeypatch.setattr(_resolver, "RELEASES", f"http://127.0.0.1:{server.server_address[1]}")
    directory = support.temp("stalled")

    async def main() -> None:
        task = asyncio.ensure_future(ggen.open_async(binary_dir=directory, backend="cpu"))
        await asyncio.to_thread(requested.wait, 10)
        started = time.monotonic()
        task.cancel()
        with pytest.raises(asyncio.CancelledError):
            await task
        assert time.monotonic() - started < 1

    try:
        asyncio.run(main())
    finally:
        server.shutdown()
        support.remove(directory)


@pytest.mark.skipif(sys.platform == "win32", reason="a shell script binary")
def test_a_cancelled_open_ends_the_process() -> None:
    directory = support.temp("hung")
    pid_file = os.path.join(directory, "pid")
    bin_dir = os.path.join(directory, ggen.SERVER_VERSION, f"{_binary.platform()}-cpu", "bin")
    os.makedirs(bin_dir)
    with open(os.path.join(bin_dir, "ggen"), "w", encoding="utf-8") as f:
        f.write(
            "#!/bin/sh\n"
            f'[ "$1" = --version ] && {{ echo "ggen {ggen.SERVER_VERSION}"; exit; }}\n'
            f"echo $$ > {pid_file}\n"
            "exec sleep 30\n"
        )
    os.chmod(os.path.join(bin_dir, "ggen"), 0o755)

    async def main() -> None:
        with pytest.raises(TimeoutError):
            async with asyncio.timeout(1):
                await ggen.open_async(binary_dir=directory, backend="cpu")

    try:
        asyncio.run(main())
        with open(pid_file, encoding="utf-8") as f:
            pid = int(f.read())
        deadline = time.monotonic() + 5
        while True:
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                break
            assert time.monotonic() < deadline, "the process outlived the cancelled open"
            time.sleep(0.05)
    finally:
        support.remove(directory)
