from __future__ import annotations

import concurrent.futures
import io
import os
import pathlib
import queue
import signal
import socket
import sys
import threading
import time
from collections.abc import Iterator
from typing import Any

import pytest

import ggen
from ggen import _binary
from ggen._session import JobState, Session
from tests import support

IMAGE: Any = {"prompt": "A white ceramic teapot.", "width": 256, "height": 256}
RAIN: Any = {"prompt": "Rain."}


@pytest.fixture
def dirs() -> Iterator[dict[str, str]]:
    created = {"bin": support.binary_dir(), "models": support.temp("models"), "out": support.temp("out")}
    yield created
    support.remove(*created.values())


@pytest.fixture
def options(dirs: dict[str, str]) -> dict[str, Any]:
    return {"binary_dir": dirs["bin"], "model_dir": dirs["models"], "backend": "cpu", "engine": "fake"}


@pytest.fixture
def g(options: dict[str, Any]) -> Iterator[ggen.GGen]:
    with ggen.open(**options) as session:
        yield session


def test_outputs_can_be_read_streamed_and_saved_and_unsaved_ones_go_at_close(
    options: dict[str, Any], dirs: dict[str, str]
) -> None:
    out = dirs["out"]
    g = ggen.open(**options)
    first = g.generate("krea2/image.generate", inputs=IMAGE, params={"seed": 1}, id="kept")
    second = g.generate("krea2/image.generate", inputs=IMAGE, params={"seed": 2})
    data = first.image.read()
    assert len(data) == first.image.size
    with first.image.open() as f:
        assert f.read() == data
    saved = os.path.join(out, "nested", "teapot.png")
    assert first.image.save(pathlib.Path(saved)) == saved
    assert first.image.file == saved
    with open(saved, "rb") as f:
        assert f.read() == data
    again = g.generate("krea2/image.generate", inputs=IMAGE, params={"seed": 1}, id="kept")
    assert again.image.file == saved
    assert again.image.read() == data
    moved = os.path.join(out, "moved.png")
    again.image.save(moved)
    assert first.image.file == moved
    other = g.generate("krea2/image.generate", inputs=IMAGE, params={"seed": 3})
    overwritten = os.path.join(out, "overwritten.png")
    other.image.save(overwritten)
    first.image.save(overwritten)
    with pytest.raises(OSError, match="overwritten"):
        _ = other.image.file
    third = g.generate("krea2/image.generate", inputs=IMAGE, params={"seed": 4})
    linked = os.path.join(out, "linked")
    os.symlink(out, linked)
    third.image.save(os.path.join(linked, "overwritten.png"))
    with pytest.raises(OSError, match="overwritten"):
        _ = first.image.file
    unsaved = second.image.file
    g.close()
    assert os.path.getsize(overwritten) == third.image.size
    assert not os.path.exists(unsaved)


def test_jobs_run_concurrently_and_report_status_and_progress(g: ggen.GGen) -> None:
    seen: list[ggen.Progress] = []
    image = g.submit("krea2/image.generate", inputs=IMAGE, params={"steps": 40}, on_progress=seen.append)
    speech = g.submit(
        "qwen3_tts/audio.speech", inputs={"prompt": "Hello.", "audios": [os.path.join(support.MEDIA, "voice.wav")]}
    )
    assert image.result().image.width == 256
    assert speech.result().audio.channels == 1
    assert seen[0].status == "queued"
    assert any(p.status == "running" and p.fraction is not None for p in seen)


def test_generate_from_threads(g: ggen.GGen) -> None:
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        results = list(
            pool.map(lambda i: g.generate("krea2/image.generate", inputs=IMAGE, params={"seed": i}), range(3))
        )
    assert [r.image.width for r in results] == [256] * 3


def test_a_cancelled_job_raises_cancelled_error(g: ggen.GGen) -> None:
    job: Any = None

    def on_progress(p: ggen.Progress) -> None:
        if p.fraction is not None:
            job.cancel()

    job = g.submit("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000}, on_progress=on_progress)
    with pytest.raises(concurrent.futures.CancelledError):
        job.result()
    job.cancel()
    assert g.generate("krea2/image.generate", inputs=IMAGE).image


@pytest.mark.skipif(sys.platform == "win32", reason="SIGUSR1")
def test_a_job_cancelled_from_a_signal_handler(g: ggen.GGen) -> None:
    job = g.submit("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000})
    previous = signal.signal(signal.SIGUSR1, lambda *_: job.cancel())
    try:
        os.kill(os.getpid(), signal.SIGUSR1)
        with pytest.raises(concurrent.futures.CancelledError):
            job.result()
    finally:
        signal.signal(signal.SIGUSR1, previous)


@pytest.mark.skipif(sys.platform == "win32", reason="SIGINT")
def test_an_interrupt_while_generating_cancels_the_job(g: ggen.GGen) -> None:
    running = threading.Event()

    def on_progress(p: ggen.Progress) -> None:
        if p.fraction is not None:
            running.set()

    def interrupt() -> None:
        if running.wait(10):
            os.kill(os.getpid(), signal.SIGINT)

    threading.Thread(target=interrupt).start()
    with pytest.raises(KeyboardInterrupt):
        g.generate(
            "stable_audio/audio.generate",
            inputs=RAIN,
            params={"steps": 1000},
            id="interrupted",
            on_progress=on_progress,
        )
    deadline = time.monotonic() + 10
    while True:
        try:
            g.generate("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000}, id="interrupted")
        except ggen.GGenError as e:
            assert e.code == "JOB_CONFLICT" and time.monotonic() < deadline
            time.sleep(0.05)
        except concurrent.futures.CancelledError:
            return


def test_result_times_out(g: ggen.GGen) -> None:
    job = g.submit("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000})
    with pytest.raises(TimeoutError):
        job.result(timeout=0.01)
    job.cancel()


def test_close_cancels_running_jobs(options: dict[str, Any]) -> None:
    g = ggen.open(**options)
    job = g.submit("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000})
    time.sleep(0.1)
    g.close()
    with pytest.raises(concurrent.futures.CancelledError):
        job.result()
    assert g.closed
    g.close()


def test_a_process_that_died_fails_jobs_with_process_exited_and_its_stderr(g: ggen.GGen) -> None:
    job = g.submit("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000})
    time.sleep(0.1)
    os.kill(g.pid, signal.SIGKILL if hasattr(signal, "SIGKILL") else signal.SIGTERM)
    with pytest.raises(ggen.GGenError) as running:
        job.result()
    with pytest.raises(ggen.GGenError) as after:
        g.generate("krea2/image.generate", inputs=IMAGE)
    for error in (running.value, after.value):
        assert error.code == "PROCESS_EXITED"
        assert isinstance(error.stderr, str)


def test_a_job_id_resubmitted_while_running_is_a_conflict(g: ggen.GGen) -> None:
    first = g.submit("krea2/image.generate", inputs=IMAGE, params={"steps": 10}, id="same")
    with pytest.raises(ggen.GGenError) as raised:
        g.submit("krea2/image.generate", inputs=IMAGE, id="same")
    assert raised.value.code == "JOB_CONFLICT"
    assert first.result().image


def test_a_job_id_that_is_not_a_utf8_str_is_refused_before_sending(g: ggen.GGen) -> None:
    for job_id in ("\ud800", 1):
        with pytest.raises(ggen.GGenError) as raised:
            g.submit("krea2/image.generate", inputs=IMAGE, id=job_id)  # type: ignore[call-overload]
        assert (raised.value.code, raised.value.field) == ("INPUT_INVALID", "id")


def test_a_result_is_the_class_of_its_kind_and_formats(g: ggen.GGen) -> None:
    assert type(g.generate("krea2/image.generate", inputs=IMAGE)) is ggen.Krea2ImageGenerateResult
    video: ggen.Ltx2VideoGenerateInputs = {"prompt": "Steam.", "width": 64, "height": 64}
    frames = g.generate("ltx2/video.generate", inputs=video, params={"length": 9}, formats={"images": "png"})
    assert type(frames) is ggen.Ltx2VideoGenerateFramesResult
    assert sorted(frames) == ["frames"]
    assert len(frames.frames) == 9
    frame = g.generate("ltx2/video.generate", inputs=video, params={"length": 9}, formats={"image": "png", "frame": 3})
    assert type(frame) is ggen.Ltx2VideoGenerateFrameResult
    assert sorted(frame) == ["image"]
    assert frame.image.media_type == "image/png"
    audio = g.generate("ltx2/video.generate", inputs=video, params={"length": 9}, formats={"audio": "wav"})
    assert type(audio) is ggen.Ltx2VideoGenerateAudioResult
    assert sorted(audio) == ["audio"]
    assert audio.audio.media_type == "audio/wav"
    omitted = g.generate("ltx2/video.generate", inputs=video, params={"length": 9})
    assert type(omitted) is ggen.Ltx2VideoGenerateResult
    assert sorted(omitted) == ["video"]
    chosen: ggen.VideoFormats | ggen.VideoFramesFormats = {"video": "webm"}
    either = g.generate("ltx2/video.generate", inputs=video, params={"length": 9}, formats=chosen)
    assert isinstance(either, ggen.Ltx2VideoGenerateResult)
    assert either.video.count == 9


def test_text_is_sent_and_read_as_utf8(g: ggen.GGen) -> None:
    result = g.generate("krea2/image.generate", inputs={"prompt": "白いティーポット", "width": 256, "height": 256})
    assert result.request["inputs"]["prompt"] == "白いティーポット"


def test_waiting_in_a_progress_callback_is_refused_before_submitting(g: ggen.GGen) -> None:
    nested: list[BaseException] = []

    def on_progress(p: ggen.Progress) -> None:
        if p.status == "running" and not nested:
            try:
                g.generate("krea2/image.generate", inputs=IMAGE, id="nested")
            except RuntimeError as e:
                nested.append(e)

    g.generate("krea2/image.generate", inputs=IMAGE, on_progress=on_progress)
    assert len(nested) == 1
    assert g.generate("krea2/image.generate", inputs=IMAGE, id="nested").image


def test_a_progress_callback_that_raises_fails_only_its_own_job(g: ggen.GGen) -> None:
    class Raised(Exception):
        pass

    def on_progress(p: ggen.Progress) -> None:
        if p.fraction is not None:
            raise Raised("callback")

    job = g.submit("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000}, on_progress=on_progress)
    with pytest.raises(Raised):
        job.result()

    def wait(p: ggen.Progress) -> None:
        if p.status == "running":
            g.health()

    waiting = g.submit("krea2/image.generate", inputs=IMAGE, on_progress=wait)
    with pytest.raises(RuntimeError):
        waiting.result()
    assert g.generate("krea2/image.generate", inputs=IMAGE).image


def test_close_in_a_progress_callback_is_refused_and_leaves_the_session_open(g: ggen.GGen) -> None:
    def on_progress(p: ggen.Progress) -> None:
        if p.status == "running":
            g.close()

    job = g.submit("krea2/image.generate", inputs=IMAGE, on_progress=on_progress)
    with pytest.raises(RuntimeError):
        job.result()
    assert not g.closed
    assert g.generate("krea2/image.generate", inputs=IMAGE).image


def test_a_request_over_the_session_line_limit_is_refused_before_sending(g: ggen.GGen) -> None:
    with pytest.raises(ggen.GGenError) as raised:
        g.generate("krea2/image.generate", inputs={"prompt": "a" * (17 << 20), "width": 256, "height": 256})
    assert raised.value.code == "PAYLOAD_TOO_LARGE"
    assert g.generate("krea2/image.generate", inputs=IMAGE).image


def test_media_inputs_take_paths_and_frames(g: ggen.GGen) -> None:
    voice = pathlib.Path(support.MEDIA) / "voice.wav"
    result = g.generate("qwen3_tts/audio.speech", inputs={"prompt": "Hello.", "audios": [voice]})
    assert result.audio.channels == 1
    assert result.request["kind"] == "qwen3_tts/audio.speech"
    assert result.request["inputs"]["audios"][0]["upload"].startswith("sha256:")
    frames = g.generate(
        "ltx2/video.generate",
        inputs={"prompt": "Steam.", "width": 64, "height": 64},
        params={"length": 9},
        formats={"images": "png"},
    )
    upscaled = g.generate(
        "seedvr2/video.upscale",
        inputs={"videos": [{"frames": [frame.file for frame in frames.frames], "fps": 24}]},
    )
    assert upscaled.video.count == 9


def test_download_false_fetches_no_weights(options: dict[str, Any]) -> None:
    with ggen.open(**options, download=False) as g:
        with pytest.raises(ggen.GGenError) as raised:
            g.generate("krea2/image.generate", inputs=IMAGE)
        assert raised.value.code == "MODEL_UNAVAILABLE"


def test_fetch_downloads_the_weights_of_a_kind(g: ggen.GGen) -> None:
    g.fetch("krea2/image.generate")
    with pytest.raises(ggen.GGenError) as raised:
        g.fetch("nope")  # type: ignore[call-overload]
    assert (raised.value.code, raised.value.field) == ("UNSUPPORTED", "model.kind")


def test_device_selects_the_index_of_a_device_of_the_backend(options: dict[str, Any]) -> None:
    ggen.open(**options, device=0).close()
    with pytest.raises(ggen.GGenError, match="unavailable device index"):
        ggen.open(**options, device=1)


def test_options_of_a_local_session_are_refused_with_url_and_api_key_without_it(dirs: dict[str, str]) -> None:
    with pytest.raises(ggen.GGenError) as relay:
        ggen.open(binary_dir=dirs["bin"], url="http://127.0.0.1:1", device=1, backend="cpu", model_dir=dirs["models"])
    assert (relay.value.code, relay.value.field, relay.value.message) == (
        "INPUT_INVALID",
        "model_dir",
        "model_dir, backend, device: only without url",
    )
    with pytest.raises(ggen.GGenError) as local:
        ggen.open(binary_dir=dirs["bin"], api_key="secret")
    assert (local.value.code, local.value.field) == ("INPUT_INVALID", "api_key")


def test_bundle_takes_binary_dir_and_backends_together(dirs: dict[str, str]) -> None:
    cases: list[tuple[dict[str, Any], str]] = [
        ({"binary_dir": dirs["out"]}, "backends"),
        ({"backends": ["cpu"]}, "binary_dir"),
    ]
    for options, field in cases:
        with pytest.raises(ggen.GGenError) as raised:
            ggen.bundle(**options)
        assert (raised.value.code, raised.value.field, raised.value.message) == (
            "INPUT_INVALID",
            field,
            "binary_dir, backends: only together",
        )


def test_an_unknown_backend_is_refused(options: dict[str, Any]) -> None:
    with pytest.raises(ggen.GGenError) as raised:
        ggen.open(**{**options, "backend": "opengl"})
    assert (raised.value.code, raised.value.field) == ("INPUT_INVALID", "backend")


def test_health_reports_the_device_and_the_loaded_model_and_fails_once_closed(options: dict[str, Any]) -> None:
    g = ggen.open(**options)
    idle = g.health()
    assert (idle["backend"], idle["device"], idle.get("loaded"), g.backend) == ("cpu", 0, None, "cpu")
    g.generate("krea2/image.generate", inputs=IMAGE)
    assert g.health()["loaded"]["family"] == "krea2"
    g.close()
    with pytest.raises(ggen.GGenError):
        g.health()


def test_a_missing_binary_with_download_false_is_binary_unavailable() -> None:
    empty = support.temp("empty")
    try:
        for backend in ("cpu", "auto"):
            with pytest.raises(ggen.GGenError) as raised:
                ggen.open(binary_dir=empty, backend=backend, download=False)
            assert raised.value.code == "BINARY_UNAVAILABLE"
    finally:
        support.remove(empty)


@pytest.mark.skipif(sys.platform == "win32", reason="a shell script binary")
def test_an_interrupted_start_ends_the_process() -> None:
    directory = support.temp("hung")
    try:
        bin_dir = os.path.join(directory, ggen.SERVER_VERSION, f"{_binary.platform()}-cpu", "bin")
        os.makedirs(bin_dir)
        with open(os.path.join(bin_dir, "ggen"), "w", encoding="utf-8") as f:
            f.write(
                "#!/bin/sh\n"
                f'[ "$1" = --version ] && {{ echo "ggen {ggen.SERVER_VERSION}"; exit; }}\n'
                f"echo $$ > {directory}/pid\n"
                "exec sleep 30\n"
            )
        os.chmod(os.path.join(bin_dir, "ggen"), 0o755)
        threading.Timer(
            1, lambda: signal.raise_signal(signal.SIGINT) if os.path.exists(f"{directory}/pid") else None
        ).start()
        with pytest.raises(KeyboardInterrupt):
            ggen.open(binary_dir=directory, backend="cpu")
        with open(f"{directory}/pid", encoding="utf-8") as f:
            pid = int(f.read())
        with pytest.raises(ProcessLookupError):
            os.kill(pid, 0)
    finally:
        support.remove(directory)


def test_a_binary_dir_that_is_a_file_is_binary_unavailable(dirs: dict[str, str]) -> None:
    file = os.path.join(dirs["out"], "file")
    open(file, "w").close()
    with pytest.raises(ggen.GGenError) as raised:
        ggen.open(binary_dir=file, backend="cpu")
    assert raised.value.code == "BINARY_UNAVAILABLE"


def test_a_session_that_fails_to_start_reports_its_error(dirs: dict[str, str]) -> None:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    with pytest.raises(ggen.GGenError):
        ggen.open(binary_dir=dirs["bin"], url=f"http://127.0.0.1:{port}")


def test_url_relays_jobs_to_a_server_with_the_api_key(dirs: dict[str, str]) -> None:
    args = ["--engine", "fake", "--model-dir", dirs["models"]]
    with support.serve(args, {"GGEN_API_KEY": "secret"}) as port:
        url = f"http://127.0.0.1:{port}"
        with ggen.open(binary_dir=dirs["bin"], url=url, api_key="secret", download=False) as g:
            assert g.generate("krea2/image.generate", inputs=IMAGE).image.height == 256
            assert g.health()["loaded"]["family"] == "krea2"
        with pytest.raises(ggen.GGenError):
            ggen.open(binary_dir=dirs["bin"], url=url, api_key="wrong")


def test_serve_starts_a_server_that_url_relays_to_and_close_ends_it(dirs: dict[str, str]) -> None:
    with ggen.serve(
        binary_dir=dirs["bin"], model_dir=dirs["models"], backend="cpu", engine="fake", host="0.0.0.0", api_key="secret"
    ) as server:
        assert (server.backend, server.host, server.url) == ("cpu", "0.0.0.0", f"http://127.0.0.1:{server.port}")
        with ggen.open(binary_dir=dirs["bin"], url=server.url, api_key="secret") as g:
            assert g.generate("krea2/image.generate", inputs=IMAGE).image.height == 256
    server.wait()
    with pytest.raises(ProcessLookupError):
        os.kill(server.pid, 0)


def test_the_callers_api_key_is_not_passed_on(dirs: dict[str, str], monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("GGEN_API_KEY", "secret")
    options: dict[str, Any] = {
        "binary_dir": dirs["bin"],
        "model_dir": dirs["models"],
        "backend": "cpu",
        "engine": "fake",
    }
    with ggen.serve(**options) as server, ggen.open(binary_dir=dirs["bin"], url=server.url):
        pass
    with ggen.serve(**options, api_key="secret") as server, pytest.raises(ggen.GGenError) as raised:
        ggen.open(binary_dir=dirs["bin"], url=server.url)
    assert raised.value.code == "UNAUTHORIZED"


def test_an_empty_api_key_starts_no_server(dirs: dict[str, str]) -> None:
    with pytest.raises(ggen.GGenError):
        ggen.serve(binary_dir=dirs["bin"], model_dir=dirs["models"], backend="cpu", engine="fake", api_key="")


def test_a_server_that_fails_to_start_reports_its_error(dirs: dict[str, str]) -> None:
    with pytest.raises(ggen.GGenError) as raised:
        ggen.serve(binary_dir=dirs["bin"], backend="cpu", engine="fake", host="localhost")
    assert raised.value.code == "PROCESS_EXITED"
    assert "localhost" in (raised.value.stderr or "")


@pytest.mark.skipif(sys.platform == "win32", reason="a shell script binary")
def test_a_server_whose_first_line_is_not_the_listening_event_is_process_exited() -> None:
    directory = support.temp("null")
    try:
        bin_dir = os.path.join(directory, ggen.SERVER_VERSION, f"{_binary.platform()}-cpu", "bin")
        os.makedirs(bin_dir)
        with open(os.path.join(bin_dir, "ggen"), "w", encoding="utf-8") as f:
            f.write(
                "#!/bin/sh\n"
                f'[ "$1" = --version ] && {{ echo "ggen {ggen.SERVER_VERSION}"; exit; }}\n'
                "echo null\n"
                "exec sleep 60\n"
            )
        os.chmod(os.path.join(bin_dir, "ggen"), 0o755)
        with pytest.raises(ggen.GGenError) as raised:
            ggen.serve(binary_dir=directory, backend="cpu")
        assert raised.value.code == "PROCESS_EXITED"
    finally:
        support.remove(directory)


@pytest.mark.skipif(sys.platform == "win32", reason="SIGKILL")
def test_a_server_that_exits_on_its_own_fails_wait(dirs: dict[str, str]) -> None:
    server = ggen.serve(binary_dir=dirs["bin"], model_dir=dirs["models"], backend="cpu", engine="fake")
    os.kill(server.pid, signal.SIGKILL)
    with pytest.raises(ggen.GGenError) as raised:
        server.wait()
    assert raised.value.code == "PROCESS_EXITED"


def test_an_unknown_kind_is_rejected(g: ggen.GGen) -> None:
    with pytest.raises(ggen.GGenError) as raised:
        g.generate("constructor", inputs=IMAGE)  # type: ignore[call-overload]
    assert raised.value.code


def test_a_cancel_reaches_only_the_job_it_was_for() -> None:
    class Stdin(io.BytesIO):
        def close(self) -> None:
            self.written = self.getvalue()
            super().close()

    session: Any = object.__new__(Session)
    session._lock = threading.Lock()
    session._stdin = Stdin()
    session._outbox = queue.SimpleQueue()
    ended, resubmitted = JobState("same"), JobState("same")
    session._pending = {"same": resubmitted}
    session.cancel(ended)
    session.cancel(resubmitted)
    session._outbox.put(None)
    session._write_lines()
    assert session._stdin.written == b'{"type": "cancel", "id": "same"}\n'


def test_an_error_event_without_an_error_fails_its_job_with_internal() -> None:
    rejected: list[BaseException] = []

    class Job(JobState):
        def reject(self, error: BaseException) -> None:
            rejected.append(error)

    session: Any = object.__new__(Session)
    session._lock = threading.Lock()
    session._queries = {}
    session._pending = {"failed": Job("failed"), "error": Job("error")}
    session._receive({"type": "failed", "id": "failed", "log": []})
    session._receive({"type": "error", "id": "error"})
    assert [(getattr(e, "code", None), str(e)) for e in rejected] == [
        ("INTERNAL", "an error event without an error")
    ] * 2


def test_a_number_the_session_cannot_read_is_refused_before_sending(g: ggen.GGen) -> None:
    deep: Any = []
    for _ in range(120):
        deep = [deep]
    for params in ({"cfgScale": float("nan")}, {"seed": 10**400}, {"seed": deep}):
        with pytest.raises(ggen.GGenError) as raised:
            g.generate("krea2/image.generate", inputs=IMAGE, params=params)  # type: ignore[call-overload]
        assert raised.value.code == "INPUT_INVALID"
    assert g.generate("krea2/image.generate", inputs=IMAGE).image


FORK = pytest.mark.skipif(not hasattr(os, "fork"), reason="fork is not available")


def _in_child(body: Any) -> str:
    reader, writer = os.pipe()
    pid = os.fork()
    if pid == 0:
        os.close(reader)
        try:
            outcome = str(body())
        except BaseException as e:
            outcome = f"raised {e!r}"
        os.write(writer, outcome.encode())
        os._exit(0)
    os.close(writer)
    with os.fdopen(reader) as f:
        outcome = f.read()
    os.waitpid(pid, 0)
    return outcome


@FORK
@pytest.mark.filterwarnings("ignore::DeprecationWarning")
def test_a_session_from_before_a_fork_is_refused_in_the_child_and_still_closes_in_the_parent(
    options: dict[str, Any],
) -> None:
    g = ggen.open(**options)

    def child() -> str:
        try:
            g.generate("krea2/image.generate", inputs=IMAGE)
            outcome = "generated"
        except ggen.GGenError as e:
            outcome = e.code
        g.close()
        with ggen.open(**options) as own:
            width = own.generate("krea2/image.generate", inputs=IMAGE).image.width
        return f"{outcome} {width}"

    assert _in_child(child) == "PROCESS_EXITED 256"
    pid = g.pid
    assert g.generate("krea2/image.generate", inputs=IMAGE).image
    g.close()
    with pytest.raises(ProcessLookupError):
        os.kill(pid, 0)


@FORK
@pytest.mark.filterwarnings("ignore::DeprecationWarning")
def test_a_job_from_before_a_fork_fails_in_the_child(g: ggen.GGen) -> None:
    job = g.submit("stable_audio/audio.generate", inputs=RAIN, params={"steps": 1000})

    def child() -> str:
        try:
            job.result(timeout=5)
            return "succeeded"
        except ggen.GGenError as e:
            return e.code
        except TimeoutError:
            return "waited"

    assert _in_child(child) == "PROCESS_EXITED"
    job.cancel()


@FORK
@pytest.mark.filterwarnings("ignore::DeprecationWarning")
def test_a_session_open_while_a_child_lives_ends_at_close(options: dict[str, Any]) -> None:
    g = ggen.open(**options)
    pid = os.fork()
    if pid == 0:
        time.sleep(30)
        os._exit(0)
    try:
        closer = threading.Thread(target=g.close)
        closer.start()
        closer.join(10)
        assert not closer.is_alive()
    finally:
        os.kill(pid, signal.SIGKILL)
        os.waitpid(pid, 0)


@FORK
@pytest.mark.filterwarnings("ignore::DeprecationWarning")
def test_a_server_serving_while_a_child_lives_ends_at_close(dirs: dict[str, str]) -> None:
    server = ggen.serve(binary_dir=dirs["bin"], model_dir=dirs["models"], backend="cpu", engine="fake")
    pid = os.fork()
    if pid == 0:
        time.sleep(30)
        os._exit(0)
    try:
        closer = threading.Thread(target=server.close)
        closer.start()
        closer.join(10)
        assert not closer.is_alive()
    finally:
        os.kill(pid, signal.SIGKILL)
        os.waitpid(pid, 0)
