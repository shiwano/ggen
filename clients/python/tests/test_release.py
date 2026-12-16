from __future__ import annotations

import os

import pytest

from ggen import _binary


def test_resolve_the_released_binary() -> None:
    """Downloads the CPU binary of the server version into `$GGEN_RESOLVE_DIR` and appends
    `GGEN_BIN=<its path>` to `$GGEN_RESOLVE_ENV`, for testing a release against it."""
    directory = os.environ.get("GGEN_RESOLVE_DIR")
    if not directory:
        pytest.skip("GGEN_RESOLVE_DIR is not set")
    resolved = _binary.resolve(backend="cpu", binary_dir=directory)
    with open(os.environ["GGEN_RESOLVE_ENV"], "a", encoding="utf-8") as f:
        f.write(f"GGEN_BIN={resolved.path}\n")
