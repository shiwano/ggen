from __future__ import annotations

import asyncio
import json
import os
import re
import signal
import subprocess
import time
import urllib.request
from collections.abc import Iterator
from typing import Any

import pytest

import ggen
from tests import support

KEY = "conformance-key"
with open(os.path.join(support.ROOT, "tests/conformance/runpod.json"), encoding="utf-8") as f:
    CASES: list[dict[str, Any]] = json.load(f)["cases"]


@pytest.fixture(scope="module")
def bin_dir() -> Iterator[str]:
    created = support.binary_dir()
    yield created
    support.remove(created)


class FakeRunpod:
    """`ggen-fake-provider runpod`, which `ggen` is pointed at until `close`."""

    def __init__(self, monkeypatch: pytest.MonkeyPatch) -> None:
        self._process = subprocess.Popen(
            [support.FAKE_PROVIDER, "runpod", "--ggen", support.BINARY, "--api-key", KEY, "--lease-ttl", "1"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
        assert self._process.stdout is not None
        started = json.loads(self._process.stdout.readline())
        self._control: str = started["control"]
        for name, value in {**started["env"], "RUNPOD_API_KEY": KEY}.items():
            monkeypatch.setenv(name, value)

    def call(self, method: str, path: str, body: Any = None) -> Any:
        data = None if body is None else json.dumps(body).encode()
        request = urllib.request.Request(f"{self._control}/{path}", data=data, method=method)
        with urllib.request.urlopen(request) as response:
            assert response.status == 200
            return json.load(response)

    def pods(self) -> list[dict[str, Any]]:
        pods: list[dict[str, Any]] = self.call("GET", "instances")
        return pods

    def close(self) -> None:
        assert self._process.stdin is not None and self._process.stdout is not None
        self._process.stdin.close()
        self._process.wait()
        self._process.stdout.close()


@pytest.fixture
def fake(monkeypatch: pytest.MonkeyPatch) -> Iterator[FakeRunpod]:
    created = FakeRunpod(monkeypatch)
    try:
        yield created
    finally:
        created.close()


def contains_all(actual: Any, expected: list[Any], path: str) -> None:
    assert isinstance(actual, list), f"{path}: not a list"
    assert len(actual) == len(expected), f"{path}: {actual}"
    for i, item in enumerate(expected):
        support.contains(actual[i], item, f"{path}[{i}]")


def step(s: dict[str, Any], sessions: list[ggen.GGen], fake: FakeRunpod, bin_dir: str) -> dict[str, Any]:
    if "fake" in s:
        fake.call("PATCH", "state", s["fake"])
        return {}
    if "open" in s:
        o = s["open"]
        provision: list[str] = []

        def on_provision(p: ggen.Provision) -> None:
            if not provision or provision[-1] != p.status:
                provision.append(p.status)

        runpod = ggen.Runpod(
            gpu=o["gpu"],
            name=o.get("name"),
            container_disk=o.get("containerDisk"),
            unused_timeout=o.get("unusedTimeout"),
            api_key=o.get("apiKey"),
        )
        sessions.append(
            ggen.open(
                binary_dir=bin_dir,
                runpod=runpod,
                api_key=o.get("ggenApiKey"),
                hf_token=o.get("hfToken"),
                civitai_token=o.get("civitaiToken"),
                on_provision=on_provision,
            )
        )
        return {"provision": provision}
    if "connect" in s:
        c = s["connect"]
        instance = next((i for i in ggen.instances(binary_dir=bin_dir) if i.name == c["name"]), None)
        assert instance is not None, f"no instance named {c['name']}"
        sessions.append(ggen.open(binary_dir=bin_dir, url=instance.url, api_key=c.get("ggenApiKey")))
        return {}
    if "generate" in s:
        result = sessions[-1].generate(s["generate"]["kind"], inputs=s["generate"]["inputs"])
        return {"outputs": result}
    if "close" in s:
        sessions.pop().close()
        return {}
    if "instances" in s:
        return {"instances": ggen.instances(binary_dir=bin_dir, runpod_api_key=s["instances"].get("apiKey"))}
    if "stop" in s:
        o = s["stop"]
        stopped = ggen.stop_instances(
            binary_dir=bin_dir, names=o.get("names"), force=o.get("force", False), runpod_api_key=o.get("apiKey")
        )
        return {"stopped": stopped}
    raise AssertionError(f"no action in {s}")


@pytest.mark.parametrize("case", CASES, ids=[c["name"] for c in CASES])
def test_conformance(case: dict[str, Any], fake: FakeRunpod, bin_dir: str) -> None:
    sessions: list[ggen.GGen] = []
    try:
        for i, s in enumerate(case["steps"]):
            at = f"step {i}"
            expect = s.get("expect", {})
            if "error" in expect:
                with pytest.raises(ggen.GGenError) as raised:
                    step(s, sessions, fake, bin_dir)
                assert raised.value.code == expect["error"]["code"], f"{at}: {raised.value.message}"
                if "message" in expect["error"]:
                    assert re.search(expect["error"]["message"], raised.value.message), raised.value.message
                result: dict[str, Any] = {}
            else:
                result = step(s, sessions, fake, bin_dir)
            if "provision" in expect:
                assert result["provision"] == expect["provision"], at
            if "outputs" in expect:
                support.contains(result["outputs"], expect["outputs"], f"{at}.outputs")
            if "instances" in expect:
                contains_all(result["instances"], expect["instances"], f"{at}.instances")
            if "stopped" in expect:
                contains_all(result["stopped"], expect["stopped"], f"{at}.stopped")
            if "created" in expect:
                contains_all(fake.call("GET", "created"), expect["created"], f"{at}.created")
            if "pods" in expect:
                contains_all(fake.pods(), expect["pods"], f"{at}.pods")
    finally:
        for g in reversed(sessions):
            g.close()


@pytest.mark.skipif(not hasattr(signal, "SIGKILL"), reason="needs SIGKILL")
def test_the_pod_of_a_session_that_exits_unexpectedly_stops_once_its_lease_expires(
    fake: FakeRunpod, bin_dir: str
) -> None:
    fake.call("PATCH", "state", {"placeable": ["A"]})
    g = ggen.open(binary_dir=bin_dir, runpod=ggen.Runpod(gpu="A", name="crash"))
    os.kill(g.pid, signal.SIGKILL)
    g.close()
    assert len(fake.pods()) == 1
    time.sleep(1.5)
    stopped = ggen.stop_instances(binary_dir=bin_dir, names=["crash"])
    assert [i.name for i in stopped] == ["crash"]
    assert fake.pods() == []


def wait_for_no_pods(fake: FakeRunpod) -> None:
    for _ in range(100):
        if not fake.pods():
            return
        time.sleep(0.1)
    assert fake.pods() == []


class Thrown(Exception):
    pass


def throw(_: ggen.Provision) -> None:
    raise Thrown


def test_a_raising_on_provision_fails_open_and_the_pod_is_stopped(fake: FakeRunpod, bin_dir: str) -> None:
    fake.call("PATCH", "state", {"placeable": ["A"]})
    with pytest.raises(Thrown):
        ggen.open(binary_dir=bin_dir, runpod=ggen.Runpod(gpu="A"), on_provision=throw)
    wait_for_no_pods(fake)


def test_a_raising_on_provision_fails_open_async_and_the_pod_is_stopped(fake: FakeRunpod, bin_dir: str) -> None:
    fake.call("PATCH", "state", {"placeable": ["A"]})

    async def run() -> None:
        with pytest.raises(Thrown):
            await ggen.open_async(binary_dir=bin_dir, runpod=ggen.Runpod(gpu="A"), on_provision=throw)

    asyncio.run(run())
    wait_for_no_pods(fake)


def test_cancelling_open_async_after_the_pod_is_created_stops_the_pod(fake: FakeRunpod, bin_dir: str) -> None:
    fake.call("PATCH", "state", {"placeable": ["A"], "startingReads": 1000})

    async def run() -> None:
        starting = asyncio.Event()

        def on_provision(p: ggen.Provision) -> None:
            if p.status == "starting":
                starting.set()

        task = asyncio.ensure_future(
            ggen.open_async(binary_dir=bin_dir, runpod=ggen.Runpod(gpu="A"), on_provision=on_provision)
        )
        await asyncio.wait_for(starting.wait(), 30)
        task.cancel()
        with pytest.raises(asyncio.CancelledError):
            await task

    asyncio.run(run())
    assert len(fake.call("GET", "created")) == 1
    wait_for_no_pods(fake)


def test_open_async_reports_provision_on_the_loop_and_relays_jobs(fake: FakeRunpod, bin_dir: str) -> None:
    fake.call("PATCH", "state", {"placeable": ["A"]})

    async def run() -> list[str]:
        loop = asyncio.get_running_loop()
        statuses: list[str] = []

        def on_provision(p: ggen.Provision) -> None:
            assert asyncio.get_running_loop() is loop
            statuses.append(p.status)

        async with ggen.open_async(binary_dir=bin_dir, runpod=ggen.Runpod(gpu="A"), on_provision=on_provision) as g:
            result = await g.generate(
                "krea2/image.generate", inputs={"prompt": "A white ceramic teapot.", "width": 256, "height": 256}
            )
            assert result.image.width == 256
        return statuses

    assert "waiting" in asyncio.run(run())
    assert fake.pods() == []


@pytest.mark.parametrize(
    ("options", "field"),
    [
        ({"runpod": ggen.Runpod(gpu="A"), "model_dir": "models"}, "model_dir"),
        ({"runpod": ggen.Runpod(gpu="A"), "url": "http://x"}, "url"),
        ({"runpod": ggen.Runpod(gpu="A"), "backend": "cpu"}, "backend"),
        ({"runpod": ggen.Runpod(gpu="A", name="Bad")}, "runpod.name"),
        ({"runpod": ggen.Runpod(gpu=[])}, "runpod.gpu"),
        ({"runpod": ggen.Runpod(gpu=["A", ""])}, "runpod.gpu"),
        ({"runpod": ggen.Runpod(gpu="A", container_disk=0)}, "runpod.container_disk"),
        ({"runpod": ggen.Runpod(gpu="A", unused_timeout=59)}, "runpod.unused_timeout"),
        ({"runpod": ggen.Runpod(gpu="A", unused_timeout=True)}, "runpod.unused_timeout"),
        ({"on_provision": print}, "on_provision"),
        ({"url": "http://x", "on_provision": print}, "on_provision"),
    ],
)
def test_options_of_another_mode_or_out_of_range_are_input_invalid_on_their_field(
    options: dict[str, Any], field: str, bin_dir: str
) -> None:
    with pytest.raises(ggen.GGenError) as raised:
        ggen.open(binary_dir=bin_dir, **options)
    assert (raised.value.code, raised.value.field) == ("INPUT_INVALID", field)
    with pytest.raises(ggen.GGenError) as raised:
        asyncio.run(_open_async(bin_dir, options))
    assert (raised.value.code, raised.value.field) == ("INPUT_INVALID", field)


async def _open_async(bin_dir: str, options: dict[str, Any]) -> None:
    await ggen.open_async(binary_dir=bin_dir, **options)


def test_stop_instances_refuses_an_invalid_name(bin_dir: str) -> None:
    with pytest.raises(ggen.GGenError) as raised:
        ggen.stop_instances(binary_dir=bin_dir, names=["ok", "Bad"])
    assert (raised.value.code, raised.value.field) == ("INPUT_INVALID", "names")
