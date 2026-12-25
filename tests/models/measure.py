"""Measures the operations with the requests in docs/samples/ into docs/operations.json."""

import argparse
import contextlib
import copy
import ctypes
import datetime
import hashlib
import json
import os
import re
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import traceback
from pathlib import Path

import samples
from client import MEDIA_TYPES, MODEL_DIR, TERMINAL, cuda_gpu_id, server

ROOT = Path(__file__).resolve().parents[2]
SAMPLES = ROOT / "docs" / "samples"
RESULTS = ROOT / "docs" / "operations.json"
GIB = 2**30
TIERS = (24, 16)
IDLE_BYTES = 2 * GIB
SLOW_SECONDS = 120
NVML_ERROR_NOT_SUPPORTED = 3
EXTENSIONS = {media: suffix for suffix, media in MEDIA_TYPES.items()}
DESCRIBED = (
    "name",
    "type",
    "width",
    "height",
    "count",
    "fps",
    "sampleRate",
    "channels",
    "size",
)


def files(default):
    return [default, *default.get("loras", [])]


def default_hashes(operation):
    return {
        name: [file["sha256"] for file in files(component["default"])]
        for name, component in operation["components"].items()
        if component.get("default")
    }


class Memory(ctypes.Structure):
    _fields_ = [(name, ctypes.c_ulonglong) for name in ("total", "free", "used")]


class Utilization(ctypes.Structure):
    _fields_ = [("gpu", ctypes.c_uint), ("memory", ctypes.c_uint)]


class Nvidia:
    """The GPU's memory and energy from the driver, of all processes."""

    def __init__(self):
        self.nvml = ctypes.CDLL("nvml.dll" if os.name == "nt" else "libnvidia-ml.so.1")
        self.handle = ctypes.c_void_p()
        self.check(self.nvml.nvmlInit_v2())
        uuid = cuda_gpu_id().encode()
        self.check(self.nvml.nvmlDeviceGetHandleByUUID(uuid, ctypes.byref(self.handle)))

    def check(self, code):
        if code:
            raise RuntimeError(f"NVML returned {code}")

    def used(self):
        value = Memory()
        self.check(self.nvml.nvmlDeviceGetMemoryInfo(self.handle, ctypes.byref(value)))
        return value.used

    def busy(self):
        value = Utilization()
        self.check(
            self.nvml.nvmlDeviceGetUtilizationRates(self.handle, ctypes.byref(value))
        )
        return value.gpu

    def joules(self):
        value = ctypes.c_ulonglong()
        code = self.nvml.nvmlDeviceGetTotalEnergyConsumption(
            self.handle, ctypes.byref(value)
        )
        if code == NVML_ERROR_NOT_SUPPORTED:
            return None
        self.check(code)
        return value.value / 1000

    def driver(self):
        value = ctypes.create_string_buffer(96)
        self.check(self.nvml.nvmlSystemGetDriverVersion(value, 96))
        return value.value.decode()


class Reported:
    """The GPU's memory from the server, for the backends other than CUDA."""

    def __init__(self, client):
        self.client = client

    def used(self):
        device = self.client.health()["devices"][0]
        return device["memoryTotal"] - device["memoryFree"]

    def joules(self):
        return None


class ProcessMemory(ctypes.Structure):
    _fields_ = [
        ("cb", ctypes.c_uint32),
        ("PageFaultCount", ctypes.c_uint32),
        ("PeakWorkingSetSize", ctypes.c_size_t),
        ("WorkingSetSize", ctypes.c_size_t),
        ("quotas", ctypes.c_size_t * 4),
        ("PagefileUsage", ctypes.c_size_t),
        ("PeakPagefileUsage", ctypes.c_size_t),
    ]


def windows_ram(pid):
    assert sys.platform == "win32"
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.restype = ctypes.c_void_p
    query_limited_information = 0x1000
    handle = ctypes.c_void_p(kernel.OpenProcess(query_limited_information, False, pid))
    if not handle:
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        value = ProcessMemory(cb=ctypes.sizeof(ProcessMemory))
        if not kernel.K32GetProcessMemoryInfo(handle, ctypes.byref(value), value.cb):
            raise ctypes.WinError(ctypes.get_last_error())
        return value.WorkingSetSize
    finally:
        kernel.CloseHandle(handle)


def ram(pid):
    """The process's resident bytes and, on Linux, those that no file backs."""
    if sys.platform == "win32":
        return windows_ram(pid), None
    if sys.platform == "darwin":
        size = subprocess.check_output(["ps", "-o", "rss=", "-p", str(pid)], text=True)
        return int(size) * 1024, None
    status = Path(f"/proc/{pid}/status").read_text()
    size = {
        k: int(v) * 1024
        for k, v in re.findall(r"^(\w+):\s+(\d+) kB$", status, re.MULTILINE)
    }
    return size.get("VmRSS", 0), size.get("RssAnon", 0) + size.get("RssShmem", 0)


class Sampler:
    """The peaks of the GPU's used memory and of the server's RAM since `reset`."""

    def __init__(self, gpu, pid):
        self.gpu, self.pid = gpu, pid
        self.stop = threading.Event()
        self.thread = threading.Thread(target=self.run)
        self.reset()

    def reset(self):
        self.vram = self.ram = 0
        self.anonymous = None

    def sample(self):
        self.vram = max(self.vram, self.gpu.used())
        resident, anonymous = ram(self.pid)
        self.ram = max(self.ram, resident)
        if anonymous is not None:
            self.anonymous = max(self.anonymous or 0, anonymous)

    def run(self):
        while not self.stop.wait(0.02):
            with contextlib.suppress(OSError, subprocess.CalledProcessError):
                self.sample()

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *_):
        self.stop.set()
        self.thread.join()


def registry():
    kinds = {}
    for path in sorted((ROOT / "src" / "operations").glob("*.json")):
        operation = json.loads(path.read_text(encoding="utf-8"))
        variant = f":{operation['variant']}" if operation.get("variant") else ""
        kinds[f"{operation['family']}{variant}/{operation['operation']}"] = operation
    return kinds


def directory(kind):
    model, operation = kind.split("/")
    return SAMPLES / f"{model.replace(':', '.')}-{operation.replace('.', '-')}"


def defaults(operation):
    components = sorted(operation["components"].items())
    return [
        file
        for _, component in components
        if component.get("default")
        for file in files(component["default"])
    ]


def fingerprint(kind, operation):
    """What makes a measurement or a sample stale; tests/docs.rs computes the same."""
    request = (directory(kind) / "request.json").read_bytes()
    weights = "".join(default["sha256"] for default in defaults(operation)).encode()
    return {
        "request": hashlib.sha256(request).hexdigest(),
        "weights": hashlib.sha256(weights).hexdigest(),
    }


def weight_files(operation, model_dirs):
    files = []
    for default in defaults(operation):
        paths = [Path(root) / default["file"] for root in model_dirs]
        found = next((path for path in paths if path.exists()), None)
        if found is None:
            raise RuntimeError(f"{default['file']} is not in the model directory")
        files.append(found)
    return files


def evict(files):
    """Drops the files from the page cache, so that every first run reads the disk."""
    if not hasattr(os, "posix_fadvise"):
        return
    for path in files:
        descriptor = os.open(path, os.O_RDONLY)
        try:
            os.posix_fadvise(descriptor, 0, 0, os.POSIX_FADV_DONTNEED)
        finally:
            os.close(descriptor)


@contextlib.contextmanager
def vram_limit(library, gib):
    """Makes CUDA report a GPU of `gib` GiB to the server and refuse what does not fit it.

    Memory reserved by another process does not limit the server on WSL and Windows,
    whose driver moves the reservation to system memory.
    """
    if library is None:
        yield
        return
    values = {"LD_PRELOAD": str(library), "GGEN_VRAM_LIMIT_BYTES": str(gib * GIB)}
    os.environ.update(values)
    try:
        yield
    finally:
        for name in values:
            del os.environ[name]


def uploads(value):
    if isinstance(value, dict):
        if isinstance(value.get("upload"), str):
            yield value["upload"]
        for item in value.values():
            yield from uploads(item)
    elif isinstance(value, list):
        for item in value:
            yield from uploads(item)


def variation(request, operation, index):
    """The request of a later run, with a prompt that the session has not encoded yet."""
    request = copy.deepcopy(request)
    if not index or "seed" not in operation["params"]:
        return request
    params = request.setdefault("params", {})
    params["seed"] = params.get("seed", 0) + index
    prompt = request["inputs"].get("prompt")
    if prompt and operation["operation"].startswith(("image.", "video.")):
        note = f" Variation {index}."
        if prompt.startswith("{"):
            caption = json.loads(prompt)
            caption["high_level_description"] += note
            request["inputs"]["prompt"] = json.dumps(caption)
        else:
            request["inputs"]["prompt"] = prompt + note
    return request


def run_job(client, sampler, job_id, request, deadline):
    sampler.reset()
    joules = sampler.gpu.joules()
    start = time.monotonic()
    job = client.submit(job_id, request)
    running, cancelled = None, False
    while job["status"] not in TERMINAL:
        elapsed = time.monotonic() - start
        if job["status"] != "running":
            running = None
        elif running is None:
            running = elapsed
        if elapsed > deadline and not cancelled:
            client.cancel(job_id)
            cancelled = True
        job = client.json("GET", f"/jobs/{job_id}?since={job['revision']}&waitMs=1000")
    seconds = time.monotonic() - start
    with contextlib.suppress(OSError, subprocess.CalledProcessError):
        sampler.sample()
    spent = sampler.gpu.joules()
    return (
        job,
        cancelled,
        {
            "seconds": round(seconds, 3),
            "loadSeconds": round(running or 0, 3),
            "peakVramBytes": sampler.vram,
            "peakRamBytes": sampler.ram,
            "peakAnonymousRamBytes": sampler.anonymous,
            "joules": None if spent is None else round(spent - joules, 1),
        },
    )


def describe(output):
    item = {key: output[key] for key in DESCRIBED if key in output}
    if output["type"] == "images":
        item["count"] = len(output["items"])
    return item


class Measurement:
    def __init__(self, args, device, nvidia, library, kind, operation, media):
        self.args, self.device = args, device
        self.nvidia, self.library = nvidia, library
        self.capacity = round(device["memoryTotal"] / GIB)
        self.kind, self.operation, self.media = kind, operation, media
        self.request = json.loads((directory(kind) / "request.json").read_bytes())
        self.raw = args.out / directory(kind).name
        self.files = weight_files(operation, args.model_dir)

    def tier(self, gib, deadline):
        """Runs the request on a fresh server; returns the result and the first run's outputs."""
        evict(self.files)
        baseline = self.nvidia.used() if self.nvidia else 0
        raw = self.raw / f"{gib}gib"
        raw.mkdir(parents=True, exist_ok=True)
        for path in raw.iterdir():
            path.unlink()
        runs, hashes, outputs = [], [], []
        limited = gib != self.capacity
        limit = vram_limit(self.library if limited else None, gib)
        backend = self.args.backend
        with limit, server(self.args.server, backend, self.args.model_dir) as client:
            gpu = self.nvidia or Reported(client)
            if not self.nvidia:
                baseline = gpu.used()
            served = client.json("GET", "/operations")["operations"]
            served = next((item for item in served if item["kind"] == self.kind), None)
            if not served or default_hashes(served) != default_hashes(self.operation):
                raise RuntimeError("the server has other default weights; rebuild it")
            for upload in sorted(set(uploads(self.request["inputs"]))):
                client.upload(self.media[upload])
            with Sampler(gpu, client.pid) as sampler:
                count = 1 + self.args.repeat
                while len(runs) < count:
                    index = len(runs)
                    job_id = f"run-{index}"
                    request = variation(self.request, self.operation, index)
                    try:
                        job, cancelled, run = run_job(
                            client, sampler, job_id, request, deadline
                        )
                    except OSError as error:
                        lost = {
                            "gib": gib,
                            "error": "SERVER_LOST",
                            "message": str(error),
                        }
                        return lost, None, None
                    run["peakVramBytes"] -= baseline
                    if limited and run["peakVramBytes"] > gib * GIB:
                        raise RuntimeError(f"the {gib} GiB limit did not hold")
                    (raw / f"{job_id}.log").write_text(
                        client.log(job_id), encoding="utf-8"
                    )
                    (raw / f"{job_id}.json").write_text(
                        json.dumps(job, indent=2) + "\n"
                    )
                    if job["status"] != "succeeded":
                        error = job["error"] or {}
                        failure = {
                            "gib": gib,
                            "error": "TIMEOUT"
                            if cancelled
                            else error.get("code", job["status"]),
                            "message": error.get("message", ""),
                            "failedRun": index,
                        }
                        return failure, None, None
                    if index == 0:
                        outputs = [describe(output) for output in job["outputs"]]
                        for output, path, data in client.outputs(job):
                            hashes.append(hashlib.sha256(data).hexdigest())
                            name = (
                                path.replace("/", "-") + EXTENSIONS[output["mediaType"]]
                            )
                            (raw / name).write_bytes(data)
                        if run["seconds"] > SLOW_SECONDS:
                            count = min(count, 2)
                    runs.append(run)
        first, later = runs[0], runs[1:]
        result = {
            "gib": gib,
            "peakVramBytes": max(run["peakVramBytes"] for run in runs),
            "peakRamBytes": max(run["peakRamBytes"] for run in runs),
            "firstSeconds": first["seconds"],
            "loadSeconds": first["loadSeconds"],
            "nextSeconds": round(statistics.median(run["seconds"] for run in later), 3),
            "nextRuns": [run["seconds"] for run in later],
        }
        if first["peakAnonymousRamBytes"] is not None:
            result["peakAnonymousRamBytes"] = max(
                run["peakAnonymousRamBytes"] for run in runs
            )
        if first["joules"] is not None:
            result["nextJoules"] = round(
                statistics.median(run["joules"] for run in later), 1
            )
        if result["peakVramBytes"] <= 0:
            del result["peakVramBytes"]
        return result, hashes, outputs

    def measure(self):
        first, hashes, outputs = self.tier(self.capacity, self.args.timeout)
        if "error" in first:
            raise RuntimeError(f"{first['error']} {first['message']}")
        memory = [first]
        deadline = max(SLOW_SECONDS, 10 * first["firstSeconds"])
        for gib in TIERS if self.library else ():
            if gib >= self.capacity:
                continue
            needed = self.nvidia.used() + first["peakVramBytes"] + GIB
            if not self.args.all_tiers and needed <= gib * GIB:
                memory.append({"gib": gib, "fits": True})
            elif "error" in memory[-1]:
                memory.append(
                    {"gib": gib, "error": memory[-1]["error"], "inferred": True}
                )
            else:
                result, limited, _ = self.tier(gib, deadline)
                if limited:
                    result["sameOutput"] = limited == hashes
                memory.append(result)
        version = subprocess.check_output([self.args.server, "--version"], text=True)
        commit = ["git", "rev-parse", "--short", "HEAD"]
        result = {
            **fingerprint(self.kind, self.operation),
            "date": datetime.date.today().isoformat(),
            "ggen": version.split()[1],
            "commit": subprocess.check_output(commit, cwd=ROOT, text=True).strip(),
            "backend": self.args.backend,
            "device": self.device["name"],
            "weightBytes": sum(path.stat().st_size for path in self.files),
            "outputs": outputs,
            "memory": memory,
        }
        if self.nvidia:
            result["driver"] = self.nvidia.driver()
        if not hasattr(os, "posix_fadvise"):
            result["weightsMayBeCached"] = True
        return result


def devices(binary):
    found = subprocess.run(
        [binary, "devices"], check=True, stdout=subprocess.PIPE, encoding="utf-8"
    )
    return json.loads(found.stdout)["devices"]


def require_idle(gpu):
    deadline = time.monotonic() + 15
    while gpu.used() > IDLE_BYTES or gpu.busy() > 10:
        if time.monotonic() > deadline:
            used = gpu.used() / GIB
            raise SystemExit(
                f"another process uses the GPU: {used:.1f} GiB, {gpu.busy()}%"
            )
        time.sleep(0.5)


def write(results, order):
    ordered = {kind: results[kind] for kind in order if kind in results}
    temporary = RESULTS.with_suffix(".tmp")
    text = json.dumps(ordered, indent=2, ensure_ascii=False) + "\n"
    temporary.write_text(text, encoding="utf-8", newline="\n")
    temporary.replace(RESULTS)


def summary(tier):
    if "error" in tier:
        return f"{tier['gib']} GiB {tier['error']}"
    if "fits" in tier:
        return f"{tier['gib']} GiB fits"
    return (
        f"{tier['gib']} GiB {tier['firstSeconds']:.1f}s/{tier['nextSeconds']:.1f}s"
        f" VRAM {tier.get('peakVramBytes', 0) / GIB:.1f} RAM {tier['peakRamBytes'] / GIB:.1f}"
        + ("" if tier.get("sameOutput", True) else " (output differs)")
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kinds", nargs="*", help="kinds or families; all by default")
    parser.add_argument("--server", default=str(ROOT / "target/release/ggen"))
    parser.add_argument(
        "--backend",
        default=os.environ.get("GGEN_BACKEND"),
        help="the dev shell's or the first GPU's by default",
    )
    parser.add_argument("--model-dir", action="append")
    parser.add_argument(
        "--samples", action="store_true", help="also replace the sample outputs"
    )
    parser.add_argument(
        "--missing", action="store_true", help="only what is absent or stale"
    )
    parser.add_argument(
        "--all-tiers", action="store_true", help="also the sizes that would fit"
    )
    parser.add_argument("--repeat", type=int, default=3, help="runs after the first")
    parser.add_argument(
        "--timeout", type=float, default=1800, help="seconds for one job"
    )
    parser.add_argument("--out", type=Path, default=ROOT / "tests/models/out/measure")
    args = parser.parse_args()
    args.model_dir = args.model_dir or [MODEL_DIR]
    if args.repeat < 1:
        parser.error("--repeat must be at least 1")
    operations = registry()
    chosen = [
        kind
        for kind, operation in operations.items()
        if not args.kinds or kind in args.kinds or operation["family"] in args.kinds
    ]
    if not chosen:
        parser.error("no such kind")
    if args.samples:
        samples.previews(SAMPLES / "media", SAMPLES / "previews")
    media = {
        "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest(): path
        for path in (SAMPLES / "media").iterdir()
    }
    device = next(
        (
            device
            for device in devices(args.server)
            if device["backend"] == args.backend
            or not args.backend
            and device["backend"] != "cpu"
        ),
        None,
    )
    if device is None:
        parser.error(f"no {args.backend or 'GPU'} device")
    args.backend = device["backend"]
    nvidia = Nvidia() if args.backend == "cuda" else None
    failed = []
    with tempfile.TemporaryDirectory() as temporary:
        library = None
        if nvidia and sys.platform == "linux":
            library = Path(temporary) / "vram_limit.so"
            code = Path(__file__).with_name("vram_limit.c")
            build = ["cc", "-O2", "-shared", "-fPIC", "-o", library, code, "-ldl"]
            subprocess.run(build, check=True)
        for kind in chosen:
            operation = operations[kind]
            results = json.loads(RESULTS.read_bytes()) if RESULTS.exists() else {}
            entry = results.get(kind, {})
            current = fingerprint(kind, operation)
            stale = [
                name
                for name in ("measurement", "sample")
                if any(
                    entry.get(name, {}).get(key) != value
                    for key, value in current.items()
                )
            ]
            if args.missing and not stale:
                continue
            if nvidia:
                require_idle(nvidia)
            started = time.monotonic()
            try:
                measurement = Measurement(
                    args, device, nvidia, library, kind, operation, media
                )
                entry["measurement"] = measurement.measure()
                results[kind] = entry
                write(results, operations)
                if args.samples:
                    raw = measurement.raw / f"{measurement.capacity}gib"
                    files = samples.render(raw, directory(kind), media)
                    entry["sample"] = {**current, "files": files}
            except Exception as error:
                traceback.print_exc()
                failed.append(f"{kind}: {error}")
                continue
            write(results, operations)
            tiers = "; ".join(map(summary, entry["measurement"]["memory"]))
            print(f"{kind}: {tiers} [{time.monotonic() - started:.0f}s]", flush=True)
            if "sample" in stale and not args.samples:
                print(
                    f"{kind}: the sample is absent or stale; use --samples", flush=True
                )
    if failed:
        raise SystemExit("\n".join(["failed:", *failed]))


if __name__ == "__main__":
    main()
