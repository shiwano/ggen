from __future__ import annotations

import concurrent.futures
import json
import os
import re
import signal
import threading
import time
from collections.abc import Iterator
from dataclasses import dataclass, field
from typing import Any

import pytest

import ggen
from tests import support

with open(os.path.join(support.ROOT, "tests/conformance/sessions.json"), encoding="utf-8") as f:
    CASES: list[dict[str, Any]] = json.load(f)["cases"]


@pytest.fixture(scope="module")
def bin_dir() -> Iterator[str]:
    created = support.binary_dir()
    yield created
    support.remove(created)


@dataclass
class State:
    bin_dir: str
    dir: str
    sessions: list[ggen.GGen] = field(default_factory=list)
    servers: list[ggen.Server] = field(default_factory=list)
    started: Any = None


def substitute(value: Any, state: State) -> Any:
    if isinstance(value, str):
        value = value.replace("{dir}", state.dir)
        return value.replace("{url}", state.servers[-1].url) if "{url}" in value else value
    if isinstance(value, list):
        return [substitute(v, state) for v in value]
    if isinstance(value, dict):
        if "$repeat" in value:
            return "a" * value["$repeat"]
        return {k: substitute(v, state) for k, v in value.items()}
    return value


def kill(pid: int) -> None:
    os.kill(pid, signal.SIGKILL if hasattr(signal, "SIGKILL") else signal.SIGTERM)
    deadline = time.monotonic() + 30
    while True:
        try:
            os.kill(pid, 0)
        except OSError:
            return
        assert time.monotonic() < deadline, f"process {pid} is still there"
        time.sleep(0.01)


def start(session: Any, job: dict[str, Any]) -> Any:
    running = threading.Event()

    def on_progress(p: ggen.Progress) -> None:
        if p.fraction is not None:
            running.set()

    started = session.submit(**job, on_progress=on_progress)
    assert running.wait(30), "no progress with a fraction"
    return started


def act(step: dict[str, Any], state: State) -> Any:
    sessions, servers = state.sessions, state.servers
    local = {"backend": "cpu", "engine": "fake", "model_dir": os.path.join(state.dir, "models")}
    if "write" in step:
        for name, text in step["write"].items():
            path = os.path.join(state.dir, name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
        return None
    if "serve" in step:
        serve: dict[str, Any] = {support.snake(k): v for k, v in step["serve"].items()}
        serve = {"binary_dir": state.bin_dir, **local, **serve}
        servers.append(ggen.serve(**serve))
        return servers[-1]
    if "open" in step:
        options: dict[str, Any] = {support.snake(k): v for k, v in step["open"].items()}
        base = {} if "url" in options else local
        options = {"binary_dir": state.bin_dir, **base, **options}
        sessions.append(ggen.open(**options))
        return None
    if "run" in step:
        session: Any = sessions[-1]
        return session.run(**step["run"])
    if "start" in step:
        state.started = start(sessions[-1], step["start"])
        return None
    if "cancel" in step:
        state.started.cancel()
        with pytest.raises(concurrent.futures.CancelledError):
            state.started.result()
        return None
    if "kill" in step:
        kill(servers[-1].pid if step["kill"] == "server" else sessions[-1].pid)
        return None
    if "close" in step:
        return sessions.pop().close()
    if "closeServer" in step:
        return servers[-1].close()
    if "waitServer" in step:
        return servers[-1].wait()
    raise AssertionError(f"no action in {step}")


def check(step: dict[str, Any], state: State) -> None:
    expect = step.get("expect", {})
    if "cancelled" in expect:
        with pytest.raises(concurrent.futures.CancelledError):
            act(step, state)
        return
    if "error" in expect:
        error = expect["error"]
        with pytest.raises(ggen.GGenError) as raised:
            act(step, state)
        assert raised.value.code == error["code"], raised.value.message
        if "field" in error:
            assert raised.value.field == error["field"]
        if "stderr" in error:
            assert re.search(error["stderr"], raised.value.stderr or "")
        return
    value = act(step, state)
    if "url" in expect:
        assert re.search(expect["url"], value.url), value.url
    if "outputs" in expect:
        support.check_outputs(value, expect["outputs"])
    if expect.get("expires"):
        deadline = time.monotonic() + 30
        for file in [file.file for output in value.values() for file in support.files(output)]:
            while os.path.exists(file):
                assert time.monotonic() < deadline, f"{file} outlived output_ttl"
                time.sleep(0.05)


@pytest.mark.parametrize("case", CASES, ids=[c["name"] for c in CASES])
def test_conformance(case: dict[str, Any], bin_dir: str) -> None:
    state = State(bin_dir, support.temp("sessions"))
    try:
        for step in case["steps"]:
            check(substitute(step, state), state)
    finally:
        for session in reversed(state.sessions):
            session.close()
        for server in reversed(state.servers):
            server.close()
        support.remove(state.dir)
