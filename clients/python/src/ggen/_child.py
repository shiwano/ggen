from __future__ import annotations

import contextlib
import os
import signal
import subprocess
import threading
from collections.abc import Mapping
from typing import IO, Any

from ._errors import GGenError

STDERR_TAIL = 16 * 1024


def child_environ() -> dict[str, str]:
    return {k: v for k, v in os.environ.items() if k != "GGEN_API_KEY"}


_live: set[Child] = set()
_live_lock = threading.Lock()
_abandoned: list[Any] = []


def _before_fork() -> None:
    _live_lock.acquire()


def _after_fork_in_parent() -> None:
    _live_lock.release()


def _after_fork_in_child() -> None:
    global _live_lock
    children = list(_live)
    _live.clear()
    _live_lock = threading.Lock()
    for child in children:
        child.abandon()


if hasattr(os, "register_at_fork"):
    os.register_at_fork(before=_before_fork, after_in_parent=_after_fork_in_parent, after_in_child=_after_fork_in_child)


def exit_error(command: str, code: int, stderr: str) -> GGenError:
    """`PROCESS_EXITED` for a process that exited with `code`, a negative signal number on POSIX."""
    if code < 0:
        try:
            how = signal.Signals(-code).name
        except ValueError:
            how = f"signal {-code}"
    else:
        how = str(code)
    return GGenError("PROCESS_EXITED", f"{command} exited with {how}", stderr=stderr)


class Child:
    """A `ggen` process that lives until its stdin ends."""

    def __init__(self, binary: str, args: list[str], env: Mapping[str, str]) -> None:
        self._binary = binary
        self._owner = os.getpid()
        self._stderr = ""
        self._stderr_lock = threading.Lock()
        try:
            with _live_lock:
                self._process = subprocess.Popen(
                    [binary, *args],
                    stdin=subprocess.PIPE,
                    stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE,
                    env={**child_environ(), **env},
                )
                self._stdin: IO[bytes] = self._process.stdin  # type: ignore[assignment]
                self._stdout: IO[bytes] = self._process.stdout  # type: ignore[assignment]
                self._stderr_io: IO[bytes] = self._process.stderr  # type: ignore[assignment]
                _live.add(self)
        except OSError as e:
            raise GGenError("PROCESS_EXITED", f"{binary}: {e}") from e
        self._stderr_reader = threading.Thread(target=self._read_stderr, name="ggen-stderr", daemon=True)
        self._stderr_reader.start()

    @property
    def pid(self) -> int:
        """The process ID."""
        return self._process.pid

    def kill(self) -> None:
        with contextlib.suppress(OSError):
            self._process.kill()

    def abandon(self) -> None:
        """In a forked child, which has only the calling thread: drops the parent's pipes so that
        the parent's `close` ends the process."""
        for io in (self._stdin, self._stdout, self._stderr_io):
            with contextlib.suppress(OSError, ValueError):
                os.close(io.fileno())
        _abandoned.append((self._process, self._stdin, self._stdout, self._stderr_io))

    def _is_forked(self) -> bool:
        return os.getpid() != self._owner

    def _stderr_tail(self) -> str:
        with self._stderr_lock:
            return self._stderr

    def _read_stderr(self) -> None:
        try:
            while chunk := self._stderr_io.read1(4096):  # type: ignore[attr-defined]
                text = chunk.decode("utf-8", "replace")
                with self._stderr_lock:
                    self._stderr = (self._stderr + text)[-STDERR_TAIL:]
        except (OSError, ValueError):
            pass

    def _exit(self) -> tuple[int, GGenError]:
        """Waits for the exit; returns its code and the error it is."""
        code = self._process.wait()
        self._stderr_reader.join(1)
        return code, exit_error(self._binary, code, self._stderr_tail())

    def _release(self) -> None:
        """Closes the pipes of the process, which exited."""
        with _live_lock:
            _live.discard(self)
        for io in (self._stdin, self._stdout, self._stderr_io):
            with contextlib.suppress(OSError, ValueError):
                io.close()
