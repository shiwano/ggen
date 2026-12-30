from __future__ import annotations

import asyncio
import contextlib
import ipaddress
import json
import threading
from collections.abc import Mapping
from types import TracebackType
from typing import Any

from ._child import Child
from ._errors import GGenError


class Server(Child):
    """One `ggen serve` process. It keeps the interpreter alive until it exits."""

    def __init__(self, binary: str, backend: str, args: list[str], env: Mapping[str, str]) -> None:
        self._backend = backend
        self._lock = threading.Lock()
        self._closing = False
        self._error: GGenError | None = None
        super().__init__(binary, ["serve", *args, "--exit-on-stdin-eof"], env)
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
        if self._is_forked():
            return
        with self._lock:
            self._closing = True
        with contextlib.suppress(OSError, ValueError):
            self._stdin.close()
        self.wait()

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

    def _wait(self) -> None:
        with contextlib.suppress(OSError, ValueError):
            while self._stdout.read(4096):
                pass
        self._end()

    def _end(self) -> GGenError:
        """Waits for the exit, closes the pipes, and records the error of an exit other than with 0."""
        code, error = self._exit()
        self._release()
        if code != 0:
            with self._lock:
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
