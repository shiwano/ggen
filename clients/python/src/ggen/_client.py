from __future__ import annotations

import asyncio
import concurrent.futures
import contextlib
import functools
import json
import os
import queue
import re
import threading
import uuid
from collections.abc import Callable, Generator, Mapping, Sequence
from dataclasses import dataclass
from types import TracebackType
from typing import Any, Generic, TypeVar, cast

from . import _binary as binary
from ._binary import Device, DownloadProgress, Platform
from ._errors import GGenError, LogRecord, unreadable
from ._kinds import MEDIA_INPUTS, OUTPUT_CLASSES, RESULTS, AsyncKinds, Kind, Model, SyncKinds
from ._outputs import Moves, Result
from ._server import AsyncServer, Server
from ._session import Cancelled, JobState, Progress, Provision, ProvisionHandler, Session, child_environ

R = TypeVar("R")
R_co = TypeVar("R_co", covariant=True)

ProgressCallback = Callable[[Progress], object]
LogCallback = Callable[[LogRecord], object]
PathLike = str | os.PathLike[str]
ProvisionCallback = Callable[[Provision], object]

_MISPLACED = {
    "local": ("api_key", "on_provision"),
    "url": ("model_dir", "backend", "device", "hf_token", "civitai_token", "engine", "on_provision"),
    "runpod": ("url", "model_dir", "backend", "device", "engine"),
}
_WHERE = {"local": "with url or runpod", "url": "without url", "runpod": "without runpod"}
_NAME = re.compile(r"\A[a-z0-9-]{1,32}\Z")


@dataclass(frozen=True)
class Runpod:
    """A Runpod Pod to relay the session to.

    - `gpu`: the GPU IDs, such as `NVIDIA A40`, tried in order until one can be placed.
    - `name`: `--runpod-name`: the Pod is `ggen-<name>`, and a session of the same name reuses it.
      Defaults to a random name.
    - `container_disk`: `--runpod-container-disk`: the GB of the Pod's container disk, which holds the weights.
      Defaults to 100.
    - `unused_timeout`: `--runpod-unused-timeout`: the seconds the Pod stays once no session or job uses it,
      at least 60. Defaults to 300. A reused Pod keeps the value it was created with.
    - `api_key`: defaults to the `RUNPOD_API_KEY` environment variable.
    """

    gpu: str | Sequence[str]
    name: str | None = None
    container_disk: int | None = None
    unused_timeout: int | None = None
    api_key: str | None = None


@dataclass(frozen=True)
class Instance:
    """An instance a session started on a GPU cloud, as `ggen instances list` gives it. `name` is the session's,
    such as `Runpod.name`; `url` is its server's, for opening a session with `url`; `jobs` counts queued and
    running jobs, or is None when its server does not answer."""

    provider: str
    id: str
    name: str
    gpu: str
    status: str
    created_at: str
    url: str
    jobs: int | None


def _check_name(name: object, field: str) -> None:
    if not isinstance(name, str) or not _NAME.match(name):
        raise GGenError("INPUT_INVALID", f"{field}: expected 1 to 32 of a-z, 0-9 and -", field=field)


def _check_api_key(api_key: str | None) -> None:
    if api_key == "":
        raise GGenError("INPUT_INVALID", "api_key: empty", field="api_key")


def _check_runpod(runpod: Runpod) -> None:
    gpus = [runpod.gpu] if isinstance(runpod.gpu, str) else list(runpod.gpu)
    if not gpus or any(not isinstance(gpu, str) or not gpu for gpu in gpus):
        raise GGenError("INPUT_INVALID", "runpod.gpu: expected GPU IDs", field="runpod.gpu")
    if runpod.name is not None:
        _check_name(runpod.name, "runpod.name")
    for field, least in (("container_disk", 1), ("unused_timeout", 60)):
        value = getattr(runpod, field)
        if value is not None and not (isinstance(value, int) and not isinstance(value, bool) and value >= least):
            raise GGenError(
                "INPUT_INVALID", f"runpod.{field}: expected an integer of at least {least}", field=f"runpod.{field}"
            )


class _Options:
    def __init__(
        self,
        *,
        model_dir: PathLike | Sequence[PathLike] | None,
        binary_dir: PathLike | None,
        prune_binaries: bool,
        backend: str | None,
        device: int | None,
        download: bool,
        engine: str | None,
        hf_token: str | None,
        civitai_token: str | None,
        url: str | None,
        api_key: str | None,
        on_download: Callable[[DownloadProgress], object] | None,
        runpod: Runpod | None = None,
        on_provision: ProvisionCallback | None = None,
        output_ttl: int | None = None,
    ) -> None:
        given = {
            "url": url,
            "api_key": api_key,
            "model_dir": model_dir,
            "backend": backend,
            "device": device,
            "hf_token": hf_token,
            "civitai_token": civitai_token,
            "engine": engine,
            "on_provision": on_provision,
        }
        mode = "runpod" if runpod is not None else "url" if url is not None else "local"
        misplaced = [k for k in _MISPLACED[mode] if given[k] is not None]
        if misplaced:
            raise GGenError("INPUT_INVALID", f"{', '.join(misplaced)}: only {_WHERE[mode]}", field=misplaced[0])
        _check_api_key(api_key)
        if runpod is not None:
            _check_runpod(runpod)
        self.binary_dir = os.fspath(binary_dir) if binary_dir is not None else None
        self.prune_binaries = prune_binaries is not False
        self.backend = backend if mode == "local" else binary.relay_backend()
        self.download = download is not False
        self.on_download = on_download
        self.deliver: Callable[[Callable[[], object]], object] = lambda call: call()
        self._model_dir = model_dir
        self._device = device
        self._engine = engine
        self._hf_token = hf_token
        self._civitai_token = civitai_token
        self._url = url
        self._api_key = api_key
        self._runpod = runpod
        self._output_ttl = output_ttl
        self.on_provision: ProvisionHandler | None = (
            None if on_provision is None else lambda provision, _fail: on_provision(provision)
        )

    def arguments(self, backend: str) -> tuple[list[str], dict[str, str]]:
        args, env = self._mode_arguments(backend)
        if self._output_ttl is not None:
            args.append(f"--output-ttl={self._output_ttl}")
        return args, env

    def _mode_arguments(self, backend: str) -> tuple[list[str], dict[str, str]]:
        args: list[str] = []
        env: dict[str, str] = {}
        if self._runpod is not None:
            return self._runpod_arguments(self._runpod)
        if self._url is not None:
            args += ["--url", self._url]
            if self._api_key is not None:
                env["GGEN_API_KEY"] = self._api_key
            return args, env
        dirs = (
            []
            if self._model_dir is None
            else [self._model_dir]
            if isinstance(self._model_dir, str | os.PathLike)
            else list(self._model_dir)
        )
        for directory in dirs:
            args += ["--model-dir", os.fspath(directory)]
        args += ["--backend", backend]
        if self._device is not None:
            args += ["--device", str(self._device)]
        if self._engine is not None:
            args += ["--engine", self._engine]
        if not self.download:
            args.append("--offline")
        if self._hf_token is not None:
            env["HF_TOKEN"] = self._hf_token
        if self._civitai_token is not None:
            env["CIVITAI_TOKEN"] = self._civitai_token
        return args, env

    def _runpod_arguments(self, runpod: Runpod) -> tuple[list[str], dict[str, str]]:
        name = runpod.name if runpod.name is not None else uuid.uuid4().hex[:16]
        args = [f"--runpod-name={name}"]
        args += [f"--runpod-gpu={gpu}" for gpu in ([runpod.gpu] if isinstance(runpod.gpu, str) else runpod.gpu)]
        if runpod.container_disk is not None:
            args.append(f"--runpod-container-disk={runpod.container_disk}")
        if runpod.unused_timeout is not None:
            args.append(f"--runpod-unused-timeout={runpod.unused_timeout}")
        env: dict[str, str] = {}
        if runpod.api_key is not None:
            env["RUNPOD_API_KEY"] = runpod.api_key
        if self._api_key is not None:
            env["GGEN_API_KEY"] = self._api_key
        if self._hf_token is not None:
            env["HF_TOKEN"] = self._hf_token
        if self._civitai_token is not None:
            env["CIVITAI_TOKEN"] = self._civitai_token
        return args, env

    def resolve(self, stop: threading.Event | None = None) -> tuple[binary.Resolved, list[str], dict[str, str]]:
        deliver, callback = self.deliver, self.on_download

        def on_download(progress: DownloadProgress) -> None:
            if callback is not None:
                deliver(functools.partial(callback, progress))

        resolved = binary.resolve(
            binary_dir=self.binary_dir,
            prune_binaries=self.prune_binaries,
            backend=self.backend,
            download=self.download,
            on_download=on_download,
            stop=stop,
        )
        args, env = self.arguments(resolved.backend)
        return resolved, args, env

    def start(self, stop: threading.Event | None = None) -> Session:
        resolved, args, env = self.resolve(stop)
        binary.check_stop(stop)
        return Session.start(resolved.path, args, env, stop, self.on_provision, graceful=self._runpod is not None)


def _media_ref(value: Any) -> Any:
    if isinstance(value, str | os.PathLike):
        path = os.fspath(value)
        return {"path": os.path.abspath(path) if path else path}
    if isinstance(value, list | tuple):
        return [_media_ref(v) for v in value]
    if isinstance(value, Mapping):
        ref = dict(value)
        if isinstance(ref.get("path"), str) and ref["path"]:
            ref["path"] = os.path.abspath(ref["path"])
        if "frames" in ref:
            ref["frames"] = _media_ref(ref["frames"])
        if ref.get("audio") is not None:
            ref["audio"] = _media_ref(ref["audio"])
        return ref
    return value


def _request(
    kind: str,
    inputs: Mapping[str, Any],
    formats: Mapping[str, Any] | None,
    components: Mapping[str, Any] | None,
) -> dict[str, Any]:
    converted = dict(inputs)
    for key in MEDIA_INPUTS.get(kind, ()):
        if key in converted:
            converted[key] = _media_ref(converted[key])
    request: dict[str, Any] = {"kind": kind, "inputs": converted}
    if components is not None:
        request["components"] = dict(components)
    if formats is not None:
        request["formats"] = dict(formats)
    return request


def _fetch_request(kind: str, components: Mapping[str, Any] | None, verify: bool) -> dict[str, Any]:
    model: dict[str, Any] = {"kind": str(kind)}
    if components is not None:
        model["components"] = dict(components)
    request: dict[str, Any] = {"kind": "fetch", "model": model}
    if verify:
        request["verify"] = True
    return request


def _converter(kind: str, moves: Moves) -> Callable[[Mapping[str, Any]], Result]:
    def convert(message: Mapping[str, Any]) -> Result:
        request = message["request"]
        default, by_format = RESULTS.get(kind, (Result, ()))
        formats = request.get("formats") if isinstance(request, dict) else None
        formats = formats if isinstance(formats, dict) else {}
        cls = next((c for key, c in by_format if key in formats), default)
        outputs = {output["name"]: OUTPUT_CLASSES[output["type"]](output, moves) for output in message["outputs"]}
        return cls(outputs, request)

    return convert


def _job_id(job_id: str | None) -> str:
    return str(uuid.uuid4()) if job_id is None or (isinstance(job_id, str) and not job_id) else job_id


class Job(JobState, Generic[R_co]):
    """A submitted job."""

    def __init__(
        self,
        job_id: str,
        session: Session,
        convert: Callable[[Mapping[str, Any]], R_co],
        on_progress: ProgressCallback | None,
        on_log: LogCallback | None,
    ) -> None:
        super().__init__(job_id)
        self._session = session
        self._convert = convert
        self._on_progress = on_progress
        self._on_log = on_log
        self._done = threading.Event()
        self._value: object = None
        self._error: BaseException | None = None
        self._lock = threading.Lock()

    def result(self, timeout: float | None = None) -> R_co:
        """Waits for the job to end; returns its result, or raises its `GGenError`, or
        `concurrent.futures.CancelledError` once cancelled. Raises `TimeoutError` after `timeout` seconds."""
        self._session.check_waiting()
        if not self._done.wait(timeout):
            raise TimeoutError(f"job {self.id} is still running")
        if self._error is not None:
            raise self._error
        return cast(R_co, self._value)

    def done(self) -> bool:
        return self._done.is_set()

    def cancel(self) -> None:
        """Asks the session to cancel the job; `result` then raises `concurrent.futures.CancelledError`.
        Does nothing once the job ended. Callable from a signal handler."""
        if not self.done():
            self._session.cancel(self)

    def notify_progress(self, progress: Progress) -> None:
        if self._on_progress is not None:
            try:
                self._on_progress(progress)
            except BaseException as e:
                self.fail_by(e)

    def notify_log(self, record: LogRecord) -> None:
        if self._on_log is not None:
            try:
                self._on_log(record)
            except BaseException as e:
                self.fail_by(e)

    def succeed(self, message: Mapping[str, Any]) -> None:
        try:
            value = self._convert(message)
        except Exception as e:
            self.reject(unreadable(e))
            return
        self._settle(value, None)

    def reject(self, error: BaseException) -> None:
        if isinstance(error, Cancelled):
            error = concurrent.futures.CancelledError(f"job {self.id} was cancelled")
        self._settle(None, error)

    def _settle(self, value: object, error: BaseException | None) -> None:
        with self._lock:
            if self._done.is_set():
                return
            self._value = value
            self._error = error
            self._done.set()


class GGen(SyncKinds):
    """Runs jobs in a `ggen session` child process. The process lives until `close`."""

    def __init__(self, session: Session) -> None:
        self._session = session
        self._moves = Moves()

    def __enter__(self) -> GGen:
        return self

    def __exit__(
        self, exc_type: type[BaseException] | None, exc: BaseException | None, tb: TracebackType | None
    ) -> None:
        self.close()

    @property
    def backend(self) -> str | None:
        """The backend the session runs."""
        return self._session.backend

    @property
    def pid(self) -> int:
        """The process ID of `ggen session`."""
        return self._session.pid

    @property
    def closed(self) -> bool:
        return self._session.closed

    def _submit(
        self,
        kind: str,
        *,
        inputs: Mapping[str, Any],
        formats: Mapping[str, Any] | None = None,
        components: Mapping[str, Any] | None = None,
        id: str | None = None,
        on_progress: ProgressCallback | None = None,
        on_log: LogCallback | None = None,
    ) -> Job[Result]:
        kind = str(kind)
        request = _request(kind, inputs, formats, components)
        job = Job(_job_id(id), self._session, _converter(kind, self._moves), on_progress, on_log)
        self._session.submit(job, request)
        return job

    def _run_kind(
        self,
        kind: str,
        *,
        inputs: Mapping[str, Any],
        formats: Mapping[str, Any] | None = None,
        components: Mapping[str, Any] | None = None,
        id: str | None = None,
        on_progress: ProgressCallback | None = None,
        on_log: LogCallback | None = None,
    ) -> Result:
        self._session.check_waiting()
        return _wait(
            self._submit(
                kind,
                inputs=inputs,
                formats=formats,
                components=components,
                id=id,
                on_progress=on_progress,
                on_log=on_log,
            )
        )

    def _fetch(
        self,
        kind: str,
        *,
        components: Mapping[str, Any] | None = None,
        verify: bool = False,
        id: str | None = None,
        on_progress: ProgressCallback | None = None,
        on_log: LogCallback | None = None,
    ) -> None:
        self._session.check_waiting()
        _wait(
            self._submit_fetch(
                kind, components=components, verify=verify, id=id, on_progress=on_progress, on_log=on_log
            )
        )

    def _submit_fetch(
        self,
        kind: str,
        *,
        components: Mapping[str, Any] | None = None,
        verify: bool = False,
        id: str | None = None,
        on_progress: ProgressCallback | None = None,
        on_log: LogCallback | None = None,
    ) -> Job[None]:
        job: Job[None] = Job(_job_id(id), self._session, lambda _: None, on_progress, on_log)
        self._session.submit(job, _fetch_request(kind, components, verify))
        return job

    def health(self) -> dict[str, Any]:
        """The backend, the device that runs jobs, the devices with their free memory, and the loaded model."""
        return self._session.health()

    def close(self) -> None:
        """Cancels unfinished jobs, removes unsaved outputs and ends the process."""
        self._session.close()


def _wait(job: Job[R]) -> R:
    try:
        return job.result()
    except BaseException:
        job.cancel()
        raise


def _settable(error: BaseException) -> BaseException:
    """A `StopIteration` cannot be set on a Future; it is raised wrapped, as a generator does."""
    if isinstance(error, StopIteration):
        wrapped = RuntimeError(f"a callback raised {error!r}")
        wrapped.__cause__ = error
        return wrapped
    return error


class _AsyncJob(JobState):
    def __init__(
        self,
        job_id: str,
        loop: asyncio.AbstractEventLoop,
        convert: Callable[[Mapping[str, Any]], Any],
        on_progress: ProgressCallback | None,
        on_log: LogCallback | None,
    ) -> None:
        super().__init__(job_id)
        self.future: asyncio.Future[Any] = loop.create_future()
        self._loop = loop
        self._convert = convert
        self._on_progress = on_progress
        self._on_log = on_log

    def _call_soon(self, callback: Callable[[], None]) -> None:
        with contextlib.suppress(RuntimeError):
            self._loop.call_soon_threadsafe(callback)

    def _run(self, callback: Callable[[], object]) -> None:
        if self.failure is not None or self.future.done():
            return
        try:
            callback()
        except BaseException as e:
            self.fail_by(e)

    def notify_progress(self, progress: Progress) -> None:
        on_progress = self._on_progress
        if on_progress is not None:
            self._call_soon(lambda: self._run(lambda: on_progress(progress)))

    def notify_log(self, record: LogRecord) -> None:
        on_log = self._on_log
        if on_log is not None:
            self._call_soon(lambda: self._run(lambda: on_log(record)))

    def succeed(self, message: Mapping[str, Any]) -> None:
        def settle() -> None:
            if self.future.done():
                return
            if self.failure is not None:
                self.future.set_exception(_settable(self.failure))
                return
            try:
                self.future.set_result(self._convert(message))
            except Exception as e:
                self.future.set_exception(unreadable(e))

        self._call_soon(settle)

    def reject(self, error: BaseException) -> None:
        def settle() -> None:
            if self.future.done():
                return
            if self.failure is not None:
                self.future.set_exception(_settable(self.failure))
            elif isinstance(error, Cancelled):
                self.future.cancel()
            else:
                self.future.set_exception(_settable(error))

        self._call_soon(settle)


class AsyncGGen(AsyncKinds):
    """Runs jobs in a `ggen session` child process from asyncio. The process lives until `close`."""

    def __init__(self, session: Session) -> None:
        self._session = session
        self._moves = Moves()

    async def __aenter__(self) -> AsyncGGen:
        return self

    async def __aexit__(
        self, exc_type: type[BaseException] | None, exc: BaseException | None, tb: TracebackType | None
    ) -> None:
        await self.close()

    @property
    def backend(self) -> str | None:
        """The backend the session runs."""
        return self._session.backend

    @property
    def pid(self) -> int:
        """The process ID of `ggen session`."""
        return self._session.pid

    @property
    def closed(self) -> bool:
        return self._session.closed

    async def _run(self, state: _AsyncJob, request: Mapping[str, Any]) -> Any:
        self._session.submit(state, request)
        try:
            return await state.future
        except asyncio.CancelledError:
            self._session.cancel(state)
            raise

    async def _run_kind(
        self,
        kind: str,
        *,
        inputs: Mapping[str, Any],
        formats: Mapping[str, Any] | None = None,
        components: Mapping[str, Any] | None = None,
        id: str | None = None,
        on_progress: ProgressCallback | None = None,
        on_log: LogCallback | None = None,
    ) -> Result:
        kind = str(kind)
        request = _request(kind, inputs, formats, components)
        loop = asyncio.get_running_loop()
        state = _AsyncJob(_job_id(id), loop, _converter(kind, self._moves), on_progress, on_log)
        result: Result = await self._run(state, request)
        return result

    async def _fetch(
        self,
        kind: str,
        *,
        components: Mapping[str, Any] | None = None,
        verify: bool = False,
        id: str | None = None,
        on_progress: ProgressCallback | None = None,
        on_log: LogCallback | None = None,
    ) -> None:
        loop = asyncio.get_running_loop()
        state = _AsyncJob(_job_id(id), loop, lambda _: None, on_progress, on_log)
        await self._run(state, _fetch_request(kind, components, verify))

    async def health(self) -> dict[str, Any]:
        """The backend, the device that runs jobs, the devices with their free memory, and the loaded model."""
        loop = asyncio.get_running_loop()
        future: asyncio.Future[Any] = loop.create_future()

        def answer(value: Any) -> None:
            def settle() -> None:
                if future.done():
                    return
                if isinstance(value, BaseException):
                    future.set_exception(value)
                else:
                    future.set_result(dict(value))

            with contextlib.suppress(RuntimeError):
                loop.call_soon_threadsafe(settle)

        if self._session.closed:
            raise GGenError("PROCESS_EXITED", "the session is closed")
        self._session.query_health(answer)
        result: dict[str, Any] = await future
        return result

    async def close(self) -> None:
        """Cancels unfinished jobs, removes unsaved outputs and ends the process."""
        await asyncio.to_thread(self._session.close)


def open(
    *,
    model_dir: PathLike | Sequence[PathLike] | None = None,
    binary_dir: PathLike | None = None,
    prune_binaries: bool = True,
    backend: str | None = None,
    device: int | None = None,
    download: bool = True,
    engine: str | None = None,
    hf_token: str | None = None,
    civitai_token: str | None = None,
    url: str | None = None,
    api_key: str | None = None,
    runpod: Runpod | None = None,
    on_provision: ProvisionCallback | None = None,
    output_ttl: int | None = None,
    on_download: Callable[[DownloadProgress], object] | None = None,
) -> GGen:
    """Starts a session. With `url`, jobs are relayed to that `ggen serve`, and with `runpod`, to a `ggen serve`
    on a Runpod Pod it starts; both through the CPU binary, Metal's on macOS arm64. Use it in a `with` block,
    or call `close`.

    - `model_dir`: `--model-dir`, a path or a list of paths. Defaults to the binary's default.
    - `binary_dir`: the binaries go to `<binary_dir>/<SERVER_VERSION>`. Defaults to `~/.cache/ggen/bin`.
    - `prune_binaries`: `False` keeps the other versions' directories in `binary_dir` after downloading a binary.
    - `backend`: `auto`, the default, runs the first of cuda, rocm, vulkan and cpu that
      `ggen.devices()` lists; Metal on macOS arm64.
    - `device`: the `index` of a device of the backend. Defaults to 0.
    - `download`: `False` downloads neither the binary nor weights. With `url`, only the binary.
    - `engine`: `fake` runs jobs without an engine or weights.
    - `hf_token`: passed to the process as `HF_TOKEN`, or to the Pod with `runpod`.
    - `civitai_token`: passed to the process as `CIVITAI_TOKEN`, or to the Pod with `runpod`.
    - `url`, `api_key`: the `ggen serve` to relay jobs to, and its API key. With `runpod`, `api_key` is the
      `GGEN_API_KEY` of the Pod's server. Defaults to a new Pod's random key, or a reused Pod's own.
    - `runpod`: the Pod to start, or reuse by its name.
    - `on_provision`: with `runpod`, called with a `Provision` until the Pod's server answers. What it raises
      ends the start and is raised.
    - `output_ttl`: the seconds a finished job and its unsaved outputs last. Defaults to 3600.
    - `on_download`: called with a `DownloadProgress` while the binary downloads.
    """
    options = _Options(
        model_dir=model_dir,
        binary_dir=binary_dir,
        prune_binaries=prune_binaries,
        backend=backend,
        device=device,
        download=download,
        engine=engine,
        hf_token=hf_token,
        civitai_token=civitai_token,
        url=url,
        api_key=api_key,
        runpod=runpod,
        on_provision=on_provision,
        output_ttl=output_ttl,
        on_download=on_download,
    )
    return GGen(options.start())


def serve(
    *,
    model_dir: PathLike | Sequence[PathLike] | None = None,
    binary_dir: PathLike | None = None,
    prune_binaries: bool = True,
    backend: str | None = None,
    device: int | None = None,
    download: bool = True,
    engine: str | None = None,
    hf_token: str | None = None,
    civitai_token: str | None = None,
    host: str | None = None,
    port: int | None = None,
    api_key: str | None = None,
    on_download: Callable[[DownloadProgress], object] | None = None,
) -> Server:
    """Starts a `ggen serve` with the options of a local `open` and returns once it listens.
    Use it in a `with` block, or call `close`.

    - `host`: `--host`, an IP address. Defaults to `127.0.0.1`.
    - `port`: `--port`. Defaults to 0, a free port.
    - `api_key`: the bearer token every request must carry.
    """
    options = _ServeOptions(
        _Options(
            model_dir=model_dir,
            binary_dir=binary_dir,
            prune_binaries=prune_binaries,
            backend=backend,
            device=device,
            download=download,
            engine=engine,
            hf_token=hf_token,
            civitai_token=civitai_token,
            url=None,
            api_key=None,
            on_download=on_download,
        ),
        host,
        port,
        api_key,
    )
    return options.start()


class _ServeOptions:
    def __init__(self, options: _Options, host: str | None, port: int | None, api_key: str | None) -> None:
        _check_api_key(api_key)
        self.options = options
        self.host = host
        self.port = port
        self.api_key = api_key

    def start(self, stop: threading.Event | None = None) -> Server:
        resolved, args, env = self.options.resolve(stop)
        binary.check_stop(stop)
        if self.host is not None:
            args += ["--host", self.host]
        if self.port is not None:
            args += ["--port", str(self.port)]
        if self.api_key is not None:
            env["GGEN_API_KEY"] = self.api_key
        return Server(resolved.path, resolved.backend, args, env)


class _Opening:
    """The `AsyncGGen` being opened: awaited, or used in `async with`."""

    def __init__(self, options: _Options) -> None:
        self._options = options
        self._ggen: AsyncGGen | None = None

    def __await__(self) -> Generator[Any, None, AsyncGGen]:
        return self._open().__await__()

    async def __aenter__(self) -> AsyncGGen:
        self._ggen = await self._open()
        return self._ggen

    async def __aexit__(
        self, exc_type: type[BaseException] | None, exc: BaseException | None, tb: TracebackType | None
    ) -> None:
        if self._ggen is not None:
            await self._ggen.close()

    async def _open(self) -> AsyncGGen:
        failure: list[BaseException] = []
        on_provision = self._options.on_provision
        if on_provision is not None:
            loop = asyncio.get_running_loop()

            def provision(p: Provision, fail: Callable[[BaseException], None]) -> None:
                if failure:
                    return
                try:
                    on_provision(p, fail)
                except BaseException as e:
                    failure.append(e)
                    fail(e)

            self._options.on_provision = lambda p, fail: loop.call_soon_threadsafe(provision, p, fail)
        session = await _start_on_thread(self._options, self._options.start, _end, "ggen-open")
        if failure:
            await asyncio.to_thread(session.close)
            raise failure[0]
        return AsyncGGen(session)


async def _start_on_thread(
    options: _Options, start: Callable[[threading.Event], R], end: Callable[[R], None], name: str
) -> R:
    """Runs `start` on its own thread, which the loop does not wait for at exit; `on_download` runs on the
    loop, and what `start` gives after the caller gave up on it is ended with `end`."""
    loop = asyncio.get_running_loop()
    stop = threading.Event()
    options.deliver = lambda call: _call_on_loop(loop, stop, call)
    started: asyncio.Future[R] = loop.create_future()

    def run() -> None:
        try:
            value = start(stop)
        except BaseException as e:
            error = e

            def reject() -> None:
                if not started.done():
                    started.set_exception(_settable(error))
                    if stop.is_set():
                        started.exception()

            with contextlib.suppress(RuntimeError):
                loop.call_soon_threadsafe(reject)
            return

        def resolve() -> None:
            if stop.is_set() or started.done():
                threading.Thread(target=end, args=(value,), daemon=True).start()
            else:
                started.set_result(value)

        try:
            loop.call_soon_threadsafe(resolve)
        except RuntimeError:
            end(value)

    threading.Thread(target=run, name=name, daemon=True).start()
    try:
        return await asyncio.shield(started)
    except asyncio.CancelledError:
        stop.set()
        if started.done() and not started.cancelled() and started.exception() is None:
            threading.Thread(target=end, args=(started.result(),), daemon=True).start()
        raise


def _call_on_loop(loop: asyncio.AbstractEventLoop, stop: threading.Event, callback: Callable[[], object]) -> None:
    """Runs `callback` on the loop and waits for it, raising what it raises; raises `Stopped` once `stop` is set
    or the loop is closed."""
    called: queue.SimpleQueue[BaseException | None] = queue.SimpleQueue()

    def call() -> None:
        if stop.is_set():
            return
        try:
            callback()
        except BaseException as e:
            called.put(e)
        else:
            called.put(None)

    try:
        loop.call_soon_threadsafe(call)
    except RuntimeError:
        raise binary.Stopped from None
    while True:
        try:
            error = called.get(timeout=0.1)
        except queue.Empty:
            binary.check_stop(stop)
            if loop.is_closed():
                raise binary.Stopped from None
            continue
        if error is not None:
            raise error
        return


def _end(session: Session) -> None:
    session.abort()
    session.close()


def open_async(
    *,
    model_dir: PathLike | Sequence[PathLike] | None = None,
    binary_dir: PathLike | None = None,
    prune_binaries: bool = True,
    backend: str | None = None,
    device: int | None = None,
    download: bool = True,
    engine: str | None = None,
    hf_token: str | None = None,
    civitai_token: str | None = None,
    url: str | None = None,
    api_key: str | None = None,
    runpod: Runpod | None = None,
    on_provision: ProvisionCallback | None = None,
    output_ttl: int | None = None,
    on_download: Callable[[DownloadProgress], object] | None = None,
) -> _Opening:
    """Starts a session for asyncio: `await ggen.open_async()`, or `async with ggen.open_async() as g`.
    Takes the options of `open`; `on_download` and `on_provision` run on the event loop. Cancelling the task stops
    the download and the start."""
    return _Opening(
        _Options(
            model_dir=model_dir,
            binary_dir=binary_dir,
            prune_binaries=prune_binaries,
            backend=backend,
            device=device,
            download=download,
            engine=engine,
            hf_token=hf_token,
            civitai_token=civitai_token,
            url=url,
            api_key=api_key,
            runpod=runpod,
            on_provision=on_provision,
            output_ttl=output_ttl,
            on_download=on_download,
        )
    )


class _Serving:
    """The `AsyncServer` being started: awaited, or used in `async with`."""

    def __init__(self, options: _ServeOptions) -> None:
        self._options = options
        self._server: AsyncServer | None = None

    def __await__(self) -> Generator[Any, None, AsyncServer]:
        return self._serve().__await__()

    async def __aenter__(self) -> AsyncServer:
        self._server = await self._serve()
        return self._server

    async def __aexit__(
        self, exc_type: type[BaseException] | None, exc: BaseException | None, tb: TracebackType | None
    ) -> None:
        if self._server is not None:
            await self._server.close()

    async def _serve(self) -> AsyncServer:
        server = await _start_on_thread(self._options.options, self._options.start, _kill, "ggen-serve-start")
        return AsyncServer(server)


def _kill(server: Server) -> None:
    server.kill()
    server.close()


def serve_async(
    *,
    model_dir: PathLike | Sequence[PathLike] | None = None,
    binary_dir: PathLike | None = None,
    prune_binaries: bool = True,
    backend: str | None = None,
    device: int | None = None,
    download: bool = True,
    engine: str | None = None,
    hf_token: str | None = None,
    civitai_token: str | None = None,
    host: str | None = None,
    port: int | None = None,
    api_key: str | None = None,
    on_download: Callable[[DownloadProgress], object] | None = None,
) -> _Serving:
    """Starts a `ggen serve` for asyncio: `await ggen.serve_async()`, or `async with ggen.serve_async() as s`.
    Takes the options of `serve`; `on_download` runs on the event loop. Cancelling the task stops
    the download and the start."""
    return _Serving(
        _ServeOptions(
            _Options(
                model_dir=model_dir,
                binary_dir=binary_dir,
                prune_binaries=prune_binaries,
                backend=backend,
                device=device,
                download=download,
                engine=engine,
                hf_token=hf_token,
                civitai_token=civitai_token,
                url=None,
                api_key=None,
                on_download=on_download,
            ),
            host,
            port,
            api_key,
        )
    )


def devices(
    *,
    binary_dir: PathLike | None = None,
    prune_binaries: bool = True,
    download: bool = True,
    on_download: Callable[[DownloadProgress], object] | None = None,
) -> list[Device]:
    """The devices of the backends this machine can run, as `ggen devices`."""
    return binary.list_devices(
        binary_dir=os.fspath(binary_dir) if binary_dir is not None else None,
        prune_binaries=prune_binaries,
        download=download,
        on_download=on_download,
    )


def instances(
    *,
    runpod_api_key: str | None = None,
    binary_dir: PathLike | None = None,
    prune_binaries: bool = True,
    download: bool = True,
    on_download: Callable[[DownloadProgress], object] | None = None,
) -> list[Instance]:
    """The instances that sessions started on GPU clouds, as `ggen instances list`.

    - `runpod_api_key`: defaults to the `RUNPOD_API_KEY` environment variable.
    """
    return _instances_command(["list"], runpod_api_key, binary_dir, prune_binaries, download, on_download)


def stop_instances(
    *,
    names: Sequence[str] | None = None,
    force: bool = False,
    runpod_api_key: str | None = None,
    binary_dir: PathLike | None = None,
    prune_binaries: bool = True,
    download: bool = True,
    on_download: Callable[[DownloadProgress], object] | None = None,
) -> list[Instance]:
    """Stops the instances no session or job uses, or every one with `force`, as `ggen instances stop`,
    and returns those it stopped.

    - `names`: the names to stop. Defaults to every instance.
    - `force`: stops instances with queued or running jobs too.
    - `runpod_api_key`: defaults to the `RUNPOD_API_KEY` environment variable.
    """
    names = [] if names is None else list(names)
    for name in names:
        _check_name(name, "names")
    args = ["stop", "--force"] if force else ["stop"]
    return _instances_command([*args, "--", *names], runpod_api_key, binary_dir, prune_binaries, download, on_download)


def _instances_command(
    args: list[str],
    runpod_api_key: str | None,
    binary_dir: PathLike | None,
    prune_binaries: bool,
    download: bool,
    on_download: Callable[[DownloadProgress], object] | None,
) -> list[Instance]:
    resolved = binary.resolve(
        binary_dir=os.fspath(binary_dir) if binary_dir is not None else None,
        prune_binaries=prune_binaries,
        backend=binary.relay_backend(),
        download=download,
        on_download=on_download,
    )
    env = child_environ()
    if runpod_api_key is not None:
        env["RUNPOD_API_KEY"] = runpod_api_key
    try:
        printed = json.loads(binary.run(resolved.path, ["instances", *args], env))
    except ValueError:
        printed = None
    if not isinstance(printed, list):
        raise GGenError("PROCESS_EXITED", f"{resolved.path} instances printed no instances")
    return [
        Instance(
            provider=i["provider"],
            id=i["id"],
            name=i["name"],
            gpu=i["gpu"],
            status=i["status"],
            created_at=i["createdAt"],
            url=i["url"],
            jobs=i.get("jobs"),
        )
        for i in printed
    ]


def bundle(
    *,
    models: Sequence[Kind | Model] | None = None,
    platform: Platform | None = None,
    backends: Sequence[str] | None = None,
    binary_dir: PathLike | None = None,
    model_dir: PathLike | Sequence[PathLike] | None = None,
    hf_token: str | None = None,
    civitai_token: str | None = None,
    verify: bool = False,
    on_progress: Callable[[Kind, Progress], object] | None = None,
) -> None:
    """Writes the binaries of `backends` for `platform` to `<binary_dir>/<SERVER_VERSION>` and the weights of `models`
    to `model_dir`, with the CPU binary of this machine, Metal's on macOS arm64.

    - `models`: kinds, or `{"kind", "components"}` dicts whose components replace the defaults.
    - `platform`: `linux-x86_64`, `linux-arm64`, `windows-x86_64` or `darwin-arm64`. Defaults to this machine's.
    - `backends`, `binary_dir`: given together, or neither.
    - `model_dir`: a path or a list of paths. Defaults to the binary's default, `~/.cache/ggen/models`.
    - `hf_token`: passed to the process as `HF_TOKEN`.
    - `civitai_token`: passed to the process as `CIVITAI_TOKEN`.
    - `verify`: computes the SHA-256 of each weight already in `model_dir` instead of trusting its record.
    - `on_progress`: called with the kind and its `Progress` while its weights download.
    """
    _bundle(
        models=models,
        platform=platform,
        backends=backends,
        binary_dir=binary_dir,
        model_dir=model_dir,
        hf_token=hf_token,
        civitai_token=civitai_token,
        verify=verify,
        on_progress=on_progress,
        runner=_Runner(backend=binary.relay_backend()),
    )


@dataclass(frozen=True)
class _Runner:
    """The binary that runs `bundle`."""

    backend: str
    binary_dir: str | None = None
    releases: str | None = None
    engine: str | None = None


def _bundle(
    *,
    models: Sequence[Kind | Model] | None,
    platform: str | None,
    backends: Sequence[str] | None,
    binary_dir: PathLike | None,
    model_dir: PathLike | Sequence[PathLike] | None,
    hf_token: str | None,
    civitai_token: str | None,
    verify: bool,
    on_progress: Callable[[Kind, Progress], object] | None,
    runner: _Runner,
) -> None:
    backends = list(backends or [])
    if (binary_dir is None) != (not backends):
        field = "binary_dir" if binary_dir is None else "backends"
        raise GGenError("INPUT_INVALID", "binary_dir, backends: only together", field=field)
    if binary_dir is not None:
        binary.place_binaries(
            binary_dir=os.fspath(binary_dir),
            platform=platform or binary.platform(),
            backends=backends,
            runner_dir=runner.binary_dir,
            runner_backend=runner.backend,
            releases=runner.releases,
        )
    if not models:
        return
    with open(
        binary_dir=runner.binary_dir,
        backend=runner.backend,
        engine=runner.engine,
        model_dir=model_dir,
        hf_token=hf_token,
        civitai_token=civitai_token,
    ) as g:
        for model in models:
            kind, components = (model, None) if isinstance(model, str) else (model["kind"], model.get("components"))
            callback = None if on_progress is None else functools.partial(on_progress, kind)
            g._fetch(
                kind,
                components=cast("Mapping[str, Any] | None", components),
                verify=verify,
                on_progress=callback,
            )
