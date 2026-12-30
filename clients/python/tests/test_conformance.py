from __future__ import annotations

import asyncio
import concurrent.futures
import dataclasses
import json
import math
import os
from collections.abc import Iterator
from typing import Any

import pytest

import ggen
from tests import support

DIR = os.path.join(support.ROOT, "tests/conformance")
with open(os.path.join(DIR, "cases.json"), encoding="utf-8") as f:
    CASES: list[dict[str, Any]] = json.load(f)["cases"]


@pytest.fixture(scope="module")
def dirs() -> Iterator[tuple[str, str]]:
    created = (support.binary_dir(), support.temp("models"))
    yield created
    support.remove(*created)


def options(dirs: tuple[str, str]) -> dict[str, Any]:
    return {"binary_dir": dirs[0], "model_dir": dirs[1], "backend": "cpu", "engine": "fake"}


@pytest.fixture(scope="module")
def session(dirs: tuple[str, str]) -> Iterator[ggen.GGen]:
    with ggen.open(**options(dirs)) as g:
        yield g


@pytest.fixture(scope="module")
def async_session(dirs: tuple[str, str]) -> Iterator[tuple[asyncio.Runner, ggen.AsyncGGen]]:
    with asyncio.Runner() as runner:
        g = runner.run(_open_async(dirs))
        yield runner, g
        runner.run(g.close())


async def _open_async(dirs: tuple[str, str]) -> ggen.AsyncGGen:
    return await ggen.open_async(**options(dirs))


def resolve_media(value: Any) -> Any:
    if isinstance(value, list):
        return [resolve_media(v) for v in value]
    if isinstance(value, dict):
        if isinstance(value.get("$media"), str):
            return os.path.join(DIR, "media", value["$media"])
        if isinstance(value.get("$relative"), str):
            return value["$relative"]
        if value.get("$notUtf8"):
            return "\ud800"
        if value.get("$notFinite"):
            return math.nan
        if isinstance(value.get("$nested"), int):
            nested: list[Any] = []
            for _ in range(value["$nested"] - 1):
                nested = [nested]
            return nested
        return {k: resolve_media(v) for k, v in value.items()}
    return value


def matches(actual: Any, expected: Any) -> bool:
    try:
        support.contains(actual, expected, "progress")
    except AssertionError:
        return False
    return True


def check_error(error: ggen.GGenError, expected: dict[str, Any], logged: list[ggen.LogRecord]) -> None:
    assert error.code == expected["code"]
    if "field" in expected:
        assert error.field == expected["field"]
    if "message" in expected:
        assert error.message == expected["message"]
    if expected.get("log"):
        assert error.log
        assert error.log == logged


def check_result(result: ggen.Result, expect: dict[str, Any], progress: list[ggen.Progress]) -> None:
    if "outputs" in expect:
        support.check_outputs(result, expect["outputs"])
    for name, contents in expect.get("contents", {}).items():
        output: Any = result[name]
        support.contains(dataclasses.asdict(output.parse()), contents, name)
    if "request" in expect:
        support.contains(result.request, expect["request"], "request")
    if "progress" in expect:
        assert any(matches(p, expect["progress"]) for p in progress), f"no progress matches {expect['progress']}"


@pytest.mark.parametrize("case", CASES, ids=[c["name"] for c in CASES])
def test_sync(session: ggen.GGen, case: dict[str, Any], monkeypatch: pytest.MonkeyPatch) -> None:
    if "cwd" in case:
        monkeypatch.chdir(os.path.join(DIR, case["cwd"]))
    progress: list[ggen.Progress] = []
    logged: list[ggen.LogRecord] = []
    job: Any = None

    def on_progress(p: ggen.Progress) -> None:
        progress.append(p)
        if case.get("cancel") == "onProgress" and p.fraction is not None and job is not None:
            job.cancel()

    def start() -> Any:
        if "fetch" in case:
            return session.submit_fetch(
                case["fetch"],
                components=case.get("components"),
                verify=case.get("verify", False),
                on_progress=on_progress,
                on_log=logged.append,
            )
        return session.submit(
            case["kind"],
            inputs=resolve_media(case["inputs"]),
            formats=case.get("formats"),
            id=resolve_media(case.get("id")),
            on_progress=on_progress,
            on_log=logged.append,
        )

    expect = case["expect"]
    if "error" in expect:
        with pytest.raises(ggen.GGenError) as raised:
            job = start()
            job.result()
        check_error(raised.value, expect["error"], logged)
        return
    job = start()
    if expect.get("cancelled"):
        with pytest.raises(concurrent.futures.CancelledError):
            job.result()
        return
    result = job.result()
    if "fetch" not in case:
        check_result(result, expect, progress)


@pytest.mark.parametrize("case", CASES, ids=[c["name"] for c in CASES])
def test_async(
    async_session: tuple[asyncio.Runner, ggen.AsyncGGen], case: dict[str, Any], monkeypatch: pytest.MonkeyPatch
) -> None:
    if "cwd" in case:
        monkeypatch.chdir(os.path.join(DIR, case["cwd"]))
    runner, g = async_session
    runner.run(_run_async(g, case))


async def _run_async(g: ggen.AsyncGGen, case: dict[str, Any]) -> None:
    progress: list[ggen.Progress] = []
    logged: list[ggen.LogRecord] = []
    running: list[asyncio.Future[Any]] = []

    def on_progress(p: ggen.Progress) -> None:
        progress.append(p)
        if case.get("cancel") == "onProgress" and p.fraction is not None:
            for task in running:
                task.cancel()

    task: asyncio.Future[Any]
    if "fetch" in case:
        task = asyncio.ensure_future(
            g.fetch(
                case["fetch"],
                components=case.get("components"),
                verify=case.get("verify", False),
                on_progress=on_progress,
                on_log=logged.append,
            )
        )
    else:
        task = asyncio.ensure_future(
            g.run(
                case["kind"],
                inputs=resolve_media(case["inputs"]),
                formats=case.get("formats"),
                id=resolve_media(case.get("id")),
                on_progress=on_progress,
                on_log=logged.append,
            )
        )
    running.append(task)
    expect = case["expect"]
    if expect.get("cancelled"):
        with pytest.raises(asyncio.CancelledError):
            await task
        return
    if "error" in expect:
        with pytest.raises(ggen.GGenError) as raised:
            await task
        check_error(raised.value, expect["error"], logged)
        return
    result: Any = await task
    if "fetch" not in case:
        check_result(result, expect, progress)
