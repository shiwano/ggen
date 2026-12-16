from __future__ import annotations

import asyncio
import contextlib
import ipaddress
import json
import os
import subprocess
import threading
from collections.abc import Mapping
from types import TracebackType
from typing import IO, Any

from ._errors import GGenError
from ._session import STDERR_TAIL, _abandoned, child_environ, exit_error, forget, starting


class Server:
    """One `ggen serve` process. It keeps the interpreter alive until it exits."""

    def __init__(self, binary: str, backend: str, args: list[str], env: Mapping[str, str]) -> None:
        self._binary = binary
        self._backend = backend
        self._lock = threading.Lock()
        self._stderr = ""
        self._closing = False
        self._error: GGenError | None = None
        self._forked = False
        try:
            with starting(self):
                self._process = subprocess.Popen(
                    [binary, "serve", *args, "--exit-on-stdin-eof"],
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
        self._stderr_reader = threading.Thread(target=self._read_stderr, name="ggen-serve-stderr", daemon=True)
        self._stderr_reader.start()
        try:
            self._host, self._port = self._listening()
        except BaseException:
            self._process.kill()
            self._end()
            raise
        self._waiter = threading.Thread(target=self._wait, name="ggen-serve")
        self._waiter.start()

    def __enter__(self) -> Server:
        return self

    def __exit__(
        self, exc_type: type[BaseException] | None, exc: BaseException | None, tb: TracebackType | None
    ) -> None:
        self.close()

    @property
    def backend(self) -> str:
        return self._backend

    @property
    def host(self) -> str:
        """The address it listens on."""
        return self._host

    @property
    def port(self) -> int:
        return self._port

    @property
    def url(self) -> str:
        """The URL to pass to `ggen.open`: the loopback address when it listens on every address."""
        return f"http://{_url_host(self._host)}:{self._port}"

    @property
    def pid(self) -> int:
        """The process ID of `ggen serve`."""
        return self._process.pid

    def wait(self, timeout: float | None = None) -> None:
        """Waits for the process to exit. Raises `GGenError` with `PROCESS_EXITED` unless it exited with 0
        or after `close`; `TimeoutError` after `timeout` seconds."""
        self._waiter.join(timeout)
        if self._waiter.is_alive():
            raise TimeoutError(f"{self._binary} is still running")
        with self._lock:
            if self._error is not None and not self._closing:
                raise self._error

    def close(self) -> None:
        """Cancels unfinished jobs and ends the process. Does nothing in a forked child."""
        if self._forked:
            return
        with self._lock:
            self._closing = True
        with contextlib.suppress(OSError, ValueError):
            self._stdin.close()
        self.wait()

    def kill(self) -> None:
        with contextlib.suppress(OSError):
            self._process.kill()

    def abandon(self) -> None:
        """In a forked child, which has only the calling thread: drops the parent's pipes so that
        the parent's `close` ends the process."""
        self._forked = True
        for io in (self._stdin, self._stdout, self._stderr_io):
            with contextlib.suppress(OSError, ValueError):
                os.close(io.fileno())
        _abandoned.append((self._process, self._stdin, self._stdout, self._stderr_io))

    def _listening(self) -> tuple[str, int]:
        line = self._stdout.readline()
        if not line:
            raise self._end()
        try:
            event: Any = json.loads(line)
        except ValueError:
            event = None
        if (
            not isinstance(event, dict)
            or event.get("event") != "listening"
            or not isinstance(event.get("host"), str)
            or not isinstance(event.get("port"), int)
            or isinstance(event.get("port"), bool)
        ):
            text = line.decode("utf-8", "replace").rstrip("\r\n")
            raise GGenError("PROCESS_EXITED", f"{self._binary}: unexpected output: {text}")
        return event["host"], event["port"]

    def _read_stderr(self) -> None:
        try:
            while chunk := self._stderr_io.read1(4096):  # type: ignore[attr-defined]
                text = chunk.decode("utf-8", "replace")
                with self._lock:
                    self._stderr = (self._stderr + text)[-STDERR_TAIL:]
        except (OSError, ValueError):
            pass

    def _wait(self) -> None:
        with contextlib.suppress(OSError, ValueError):
            while self._stdout.read(4096):
                pass
        self._end()

    def _end(self) -> GGenError:
        """Waits for the exit, closes the pipes, and records the error of an exit other than with 0."""
        code = self._process.wait()
        forget(self)
        self._stderr_reader.join(1)
        for io in (self._stdin, self._stdout, self._stderr_io):
            with contextlib.suppress(OSError, ValueError):
                io.close()
        with self._lock:
            error = exit_error(self._binary, code, self._stderr)
            if code != 0:
                self._error = error
        return error


class AsyncServer:
    """One `ggen serve` process for asyncio. It keeps the interpreter alive until it exits."""

    def __init__(self, server: Server) -> None:
        self._server = server

    async def __aenter__(self) -> AsyncServer:
        return self

    async def __aexit__(
        self, exc_type: type[BaseException] | None, exc: BaseException | None, tb: TracebackType | None
    ) -> None:
        await self.close()

    @property
    def backend(self) -> str:
        return self._server.backend

    @property
    def host(self) -> str:
        """The address it listens on."""
        return self._server.host

    @property
    def port(self) -> int:
        return self._server.port

    @property
    def url(self) -> str:
        """The URL to pass to `ggen.open_async`: the loopback address when it listens on every address."""
        return self._server.url

    @property
    def pid(self) -> int:
        """The process ID of `ggen serve`."""
        return self._server.pid

    async def wait(self) -> None:
        """Waits for the process to exit. Raises `GGenError` with `PROCESS_EXITED` unless it exited with 0
        or after `close`."""
        await asyncio.to_thread(self._server.wait)

    async def close(self) -> None:
        """Cancels unfinished jobs and ends the process."""
        await asyncio.to_thread(self._server.close)


def _url_host(host: str) -> str:
    if host == "0.0.0.0":
        return "127.0.0.1"
    if host == "::":
        return "[::1]"
    try:
        return f"[{host}]" if isinstance(ipaddress.ip_address(host), ipaddress.IPv6Address) else host
    except ValueError:
        return host
