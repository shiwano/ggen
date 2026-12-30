from __future__ import annotations

import contextlib
import json
import os
import queue
import signal
import subprocess
import threading
import uuid
from collections.abc import Callable, Iterator, Mapping
from dataclasses import dataclass
from typing import IO, Any

from ._binary import Stopped, check_stop
from ._errors import GGenError, LogRecord, log_record, unreadable

STDERR_TAIL = 16 * 1024
MAX_LINE_BYTES = 16 << 20
"""The default `--max-job-bytes` of `ggen session`."""


def child_environ() -> dict[str, str]:
    return {k: v for k, v in os.environ.items() if k != "GGEN_API_KEY"}


_live: set[Any] = set()
"""What owns a process's pipes: each `abandon`s them in a forked child."""
_live_lock = threading.Lock()
_abandoned: list[Any] = []


@contextlib.contextmanager
def starting(owner: Any) -> Iterator[None]:
    """Holds off a fork while `owner` starts its process; `owner` is abandoned in a forked child after."""
    with _live_lock:
        yield
        _live.add(owner)


def forget(owner: Any) -> None:
    with _live_lock:
        _live.discard(owner)


def _before_fork() -> None:
    _live_lock.acquire()


def _after_fork_in_parent() -> None:
    _live_lock.release()


def _after_fork_in_child() -> None:
    global _live_lock
    sessions = list(_live)
    _live.clear()
    _live_lock = threading.Lock()
    for session in sessions:
        session.abandon()


if hasattr(os, "register_at_fork"):
    os.register_at_fork(before=_before_fork, after_in_parent=_after_fork_in_parent, after_in_child=_after_fork_in_child)


@dataclass(frozen=True)
class Progress:
    """A `status` event. `queue_position` is set while queued; `fraction` is the progress of
    `status` from 0 to 1, or None while unknown."""

    status: str
    queue_position: int | None = None
    fraction: float | None = None


@dataclass(frozen=True)
class Provision:
    """A `provision` event, before the session is ready: `status` is `creating` the instance, `starting` its
    container, or `waiting` for its server; `elapsed_ms` is since the session started."""

    name: str
    status: str
    elapsed_ms: int


ProvisionHandler = Callable[[Provision, Callable[[BaseException], None]], object]
"""Called on the reader thread with a provision and a callable that fails the start with an error."""


class Cancelled(Exception):
    """A job ended cancelled; each API raises its own cancellation instead."""


class JobState:
    """A job in the session; the sync and async APIs settle it their own way."""

    def __init__(self, job_id: str) -> None:
        self.id = job_id
        self.failure: BaseException | None = None
        self.session: Session | None = None

    def handle(self, message: Mapping[str, Any]) -> None:
        kind = message.get("type")
        if kind == "status":
            if not isinstance(message["status"], str):
                raise TypeError("status is not a string")
            self.notify_progress(
                Progress(
                    status=message["status"],
                    queue_position=message.get("queuePosition"),
                    fraction=message.get("fraction"),
                )
            )
        elif kind == "log":
            self.notify_log(log_record(message["record"]))

    def fail_by(self, error: BaseException) -> None:
        """A callback raised `error`: the job is cancelled and then fails with it."""
        self.failure = error
        if self.session is not None:
            self.session.cancel(self)

    def notify_progress(self, progress: Progress) -> None:
        raise NotImplementedError

    def notify_log(self, record: LogRecord) -> None:
        raise NotImplementedError

    def succeed(self, message: Mapping[str, Any]) -> None:
        raise NotImplementedError

    def reject(self, error: BaseException) -> None:
        raise NotImplementedError


MAX_DEPTH = 100
"""The deepest request `ggen session` is sent; it cannot read one nested about 125 levels deep."""


def _check_values(value: Any, path: str, depth: int = 1) -> None:
    """Refuses what `ggen session` cannot read: an integer outside the 64-bit range, or nesting
    deeper than `MAX_DEPTH`."""
    if isinstance(value, bool):
        return
    if isinstance(value, int):
        if not -(1 << 63) <= value < 1 << 64:
            raise GGenError("INPUT_INVALID", f"{path}: {value} is outside the 64-bit integer range")
        return
    if not isinstance(value, Mapping | list | tuple):
        return
    if depth > MAX_DEPTH:
        raise GGenError("INPUT_INVALID", f"{path}: nested deeper than {MAX_DEPTH} levels")
    if isinstance(value, Mapping):
        for key, item in value.items():
            _check_values(item, f"{path}.{key}", depth + 1)
    else:
        for index, item in enumerate(value):
            _check_values(item, f"{path}[{index}]", depth + 1)


def exit_error(binary: str, code: int, stderr: str) -> GGenError:
    """`PROCESS_EXITED` for a process that exited with `code`, a negative signal number on POSIX."""
    if code < 0:
        try:
            how = signal.Signals(-code).name
        except ValueError:
            how = f"signal {-code}"
    else:
        how = str(code)
    return GGenError("PROCESS_EXITED", f"{binary} exited with {how}", stderr=stderr)


class Session:
    """One `ggen session` process and the JSON lines exchanged with it."""

    @classmethod
    def start(
        cls,
        binary: str,
        args: list[str],
        env: Mapping[str, str],
        stop: threading.Event | None = None,
        on_provision: ProvisionHandler | None = None,
        graceful: bool = False,
    ) -> Session:
        session = cls(binary, args, env, on_provision)
        session.graceful = graceful
        try:
            outcome = session.started(stop)
        except BaseException:
            session.abort()
            session.close()
            raise
        if outcome is None:
            return session
        session.close()
        raise outcome

    def __init__(
        self, binary: str, args: list[str], env: Mapping[str, str], on_provision: ProvisionHandler | None = None
    ) -> None:
        self.binary = binary
        self._on_provision = on_provision
        self.graceful = False
        self._start_failed = False
        self.backend: str | None = None
        self._lock = threading.Lock()
        self._close_lock = threading.Lock()
        self._pending: dict[str, JobState] = {}
        self._queries: dict[str, Callable[[Any], None]] = {}
        self._closing = False
        self._closed = False
        self._forked = False
        self._exit_error: GGenError | None = None
        self._owner = os.getpid()
        self._stderr = ""
        self._started: queue.Queue[BaseException | None] = queue.Queue()
        self._outbox: queue.SimpleQueue[str | JobState | None] = queue.SimpleQueue()
        try:
            with starting(self):
                self._process = subprocess.Popen(
                    [binary, "session", *args],
                    stdin=subprocess.PIPE,
                    stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE,
                    env={**child_environ(), **env},
                )
                self._stdin: IO[bytes] = self._process.stdin  # type: ignore[assignment]
                self._stdout: IO[bytes] = self._process.stdout  # type: ignore[assignment]
                self._stderr_io: IO[bytes] = self._process.stderr  # type: ignore[assignment]
        except OSError as e:
            raise GGenError("PROCESS_EXITED", f"{binary}: {e}") from e
        self.pid = self._process.pid
        self._stderr_reader = threading.Thread(target=self._read_stderr, name="ggen-stderr", daemon=True)
        self._writer = threading.Thread(target=self._write_lines, name="ggen-writer", daemon=True)
        self._reader = threading.Thread(target=self._read_events, name="ggen-reader", daemon=True)
        for thread in (self._stderr_reader, self._writer, self._reader):
            thread.start()

    def started(self, stop: threading.Event | None = None) -> BaseException | None:
        """The first event: None once ready, else the error that ended startup."""
        while True:
            try:
                return self._started.get(timeout=0.1)
            except queue.Empty:
                check_stop(stop)

    def fail_start(self, error: BaseException) -> None:
        """Ends the start with `error` and closes the process's stdin."""
        if self._start_failed:
            return
        self._start_failed = True
        self._started.put(error)
        self._outbox.put(None)

    @property
    def stderr(self) -> str:
        with self._lock:
            return self._stderr

    def submit(self, job: JobState, request: Mapping[str, Any]) -> None:
        if not isinstance(job.id, str):
            raise GGenError("INPUT_INVALID", "id: expected a str", field="id")
        try:
            job.id.encode("utf-8")
        except UnicodeEncodeError as e:
            raise GGenError("INPUT_INVALID", "id: not convertible to UTF-8", field="id") from e
        try:
            line = json.dumps({"type": "submit", "id": job.id, "request": request}, ensure_ascii=False, allow_nan=False)
            size = len(line.encode("utf-8"))
        except UnicodeEncodeError as e:
            raise GGenError("INPUT_INVALID", f"request: {e}") from e
        except (TypeError, ValueError) as e:
            raise GGenError("INPUT_INVALID", f"request: {e}") from e
        if size + 1 > MAX_LINE_BYTES:
            raise GGenError("PAYLOAD_TOO_LARGE", f"the request exceeds {MAX_LINE_BYTES} bytes")
        _check_values(request, "request")
        if self._is_forked():
            raise self._forked_error()
        with self._lock:
            self._check_open()
            if job.id in self._pending:
                raise GGenError("JOB_CONFLICT", f"job {job.id} is already running")
            self._pending[job.id] = job
            job.session = self
        self._outbox.put(line)

    def cancel(self, job: JobState) -> None:
        """Asks the process to cancel `job` while it is the job of its ID. Takes no lock, so a signal
        handler may call it."""
        self._outbox.put(job)

    def query_health(self, answer: Callable[[Any], None]) -> None:
        """Asks the process for the server state; `answer` receives it, or the error, on the reader thread."""
        query_id = str(uuid.uuid4())
        if self._is_forked():
            raise self._forked_error()
        with self._lock:
            self._check_open()
            self._queries[query_id] = answer
        self._outbox.put(json.dumps({"type": "health", "id": query_id}))

    def health(self) -> dict[str, Any]:
        self.check_waiting()
        answers: queue.Queue[Any] = queue.Queue()
        self.query_health(answers.put)
        result = answers.get()
        if isinstance(result, BaseException):
            raise result
        return dict(result)

    def close(self) -> None:
        """Stops the jobs left and waits for the process to exit."""
        if self._is_forked():
            return
        self.check_waiting()
        with self._close_lock:
            if self._closed:
                return
            with self._lock:
                self._closing = True
            self._outbox.put(None)
            for thread in (self._reader, self._writer, self._stderr_reader):
                thread.join()
            for io in (self._stdout, self._stderr_io):
                io.close()
            forget(self)
            self._closed = True

    @property
    def closed(self) -> bool:
        return self._closed or self._is_forked()

    def abort(self) -> None:
        """Kills the process before `close`, unless it is `graceful`: it holds a remote instance that it
        stops only on its own exit after stdin closes."""
        if not self.graceful:
            self.kill()

    def kill(self) -> None:
        with contextlib.suppress(OSError):
            self._process.kill()

    def on_reader_thread(self) -> bool:
        return threading.current_thread() is self._reader

    def check_waiting(self) -> None:
        """Refuses to wait in a forked child, and in a progress or log callback, which runs on the thread
        that reads the events."""
        if self._is_forked():
            raise self._forked_error()
        if self.on_reader_thread():
            raise RuntimeError("a progress or log callback cannot wait for a job or the session")

    def abandon(self) -> None:
        """In a forked child, which has only the calling thread: drops the parent's pipes so that
        the parent's `close` ends the process."""
        self._forked = True
        for io in (self._stdin, self._stdout, self._stderr_io):
            with contextlib.suppress(OSError, ValueError):
                os.close(io.fileno())
        _abandoned.append((self._process, self._stdin, self._stdout, self._stderr_io))

    def _is_forked(self) -> bool:
        return self._forked or os.getpid() != self._owner

    def _forked_error(self) -> GGenError:
        return GGenError(
            "PROCESS_EXITED", f"the session belongs to process {self._owner}; open another in process {os.getpid()}"
        )

    def _check_open(self) -> None:
        if self._is_forked():
            raise self._forked_error()
        if self._exit_error is not None:
            raise self._exit_error
        if self._closing:
            raise GGenError("PROCESS_EXITED", "the session is closed")

    def _read_stderr(self) -> None:
        try:
            while chunk := self._stderr_io.read1(4096):  # type: ignore[attr-defined]
                text = chunk.decode("utf-8", "replace")
                with self._lock:
                    self._stderr = (self._stderr + text)[-STDERR_TAIL:]
        except (OSError, ValueError):
            pass

    def _write_lines(self) -> None:
        try:
            while (item := self._outbox.get()) is not None:
                if isinstance(item, JobState):
                    with self._lock:
                        if self._pending.get(item.id) is not item:
                            continue
                    line = json.dumps({"type": "cancel", "id": item.id}, ensure_ascii=False)
                else:
                    line = item
                self._stdin.write(line.encode("utf-8") + b"\n")
                self._stdin.flush()
        except (OSError, ValueError):
            pass
        finally:
            with contextlib.suppress(OSError, ValueError):
                self._stdin.close()

    def _read_events(self) -> None:
        ready = False
        try:
            for line in self._stdout:
                try:
                    message = json.loads(line.decode("utf-8"))
                except ValueError:
                    continue
                if not isinstance(message, dict):
                    continue
                try:
                    if ready:
                        self._receive(message)
                    elif message.get("type") == "ready":
                        self.backend = (message.get("health") or {}).get("backend")
                        ready = True
                        self._started.put(None)
                    elif message.get("type") == "provision":
                        self._provision(message)
                    elif message.get("type") == "error":
                        self._started.put(GGenError.from_detail(message.get("error"), stderr=self.stderr))
                except Exception as e:
                    if ready:
                        self._refuse(message, unreadable(e))
                    else:
                        self.fail_start(unreadable(e))
        except (OSError, ValueError):
            pass
        finally:
            self._exited()

    def _provision(self, message: Mapping[str, Any]) -> None:
        if self._on_provision is None or self._start_failed:
            return
        provision = Provision(name=message["name"], status=message["status"], elapsed_ms=message["elapsedMs"])
        try:
            self._on_provision(provision, self.fail_start)
        except BaseException as e:
            self.fail_start(e)

    def _exited(self) -> None:
        code = self._process.wait()
        self._stderr_reader.join(1)
        error = exit_error(self.binary, code, self.stderr)
        with self._lock:
            self._exit_error = error
            jobs = list(self._pending.values())
            queries = list(self._queries.values())
            closing = self._closing
            self._pending.clear()
            self._queries.clear()
        self._started.put(error)
        self._outbox.put(None)
        for job in jobs:
            job.reject(Cancelled() if closing else error)
        for answer in queries:
            answer(error)

    def _receive(self, message: dict[str, Any]) -> None:
        job_id = message.get("id")
        if not job_id or not isinstance(job_id, str):
            return
        kind = message.get("type")
        if kind in ("health", "error"):
            with self._lock:
                answer = self._queries.get(job_id)
            if answer is not None:
                result = message["health"] if kind == "health" else GGenError.from_detail(message.get("error"))
                if kind == "health" and not isinstance(result, Mapping):
                    raise TypeError("health is not an object")
                with self._lock:
                    self._queries.pop(job_id, None)
                answer(result)
                return
        with self._lock:
            job = self._pending.get(job_id)
        if job is None:
            return
        if kind in ("status", "log"):
            if job.failure is None:
                job.handle(message)
            return
        if kind not in ("succeeded", "failed", "cancelled", "error"):
            return
        log = [log_record(r) for r in message.get("log", [])] if kind == "failed" else None
        with self._lock:
            self._pending.pop(job_id, None)
        if job.failure is not None:
            job.reject(job.failure)
        elif kind == "succeeded":
            job.succeed(message)
        elif kind == "failed":
            job.reject(GGenError.from_detail(message.get("error"), log=log))
        elif kind == "cancelled":
            job.reject(Cancelled())
        else:
            job.reject(GGenError.from_detail(message.get("error")))

    def _refuse(self, message: Mapping[str, Any], error: GGenError) -> None:
        """Fails what waits for an event that cannot be read; a job that has not ended is cancelled."""
        job_id = message["id"]
        terminal = message.get("type") in ("succeeded", "failed", "cancelled", "error")
        with self._lock:
            answer = self._queries.pop(job_id, None)
            job = self._pending.pop(job_id, None) if terminal else self._pending.get(job_id)
        if answer is not None:
            answer(error)
        elif job is not None and terminal:
            job.reject(job.failure or error)
        elif job is not None and job.failure is None:
            job.fail_by(error)


__all__ = ["Cancelled", "JobState", "Progress", "Provision", "ProvisionHandler", "Session", "Stopped"]
