from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any


@dataclass(frozen=True)
class LogRecord:
    """One line of a job log."""

    level: str
    message: str


class GGenError(Exception):
    """Every failure of this package but a cancellation. `code` is the server's `ErrorCode`,
    `BINARY_UNAVAILABLE` or `PROCESS_EXITED`."""

    def __init__(
        self,
        code: str,
        message: str,
        *,
        field: str | None = None,
        log: list[LogRecord] | None = None,
        stderr: str | None = None,
    ) -> None:
        super().__init__(message)
        self.code = code
        self.message = message
        self.field = field
        self.log = log
        self.stderr = stderr

    @classmethod
    def from_detail(cls, detail: object, *, log: list[LogRecord] | None = None, stderr: str | None = None) -> GGenError:
        if not isinstance(detail, Mapping):
            return cls("INTERNAL", "an error event without an error", log=log, stderr=stderr)
        return cls(
            str(detail.get("code")), str(detail.get("message")), field=detail.get("field"), log=log, stderr=stderr
        )


def unreadable(error: Exception) -> GGenError:
    """The failure of what waits for an event whose reading raised `error`."""
    return GGenError("INTERNAL", f"an unreadable event: {type(error).__name__}: {error}")


def log_record(record: Mapping[str, Any]) -> LogRecord:
    return LogRecord(level=record["level"], message=record["message"])
