import contextlib
import ctypes
import ctypes.util
import hashlib
import json
import os
import subprocess
import threading
import time
import urllib.request
import uuid
from pathlib import Path

MEDIA_TYPES = {
    ".png": "image/png",
    ".wav": "audio/wav",
    ".ogg": "audio/ogg",
    ".webm": "video/webm",
    ".json": "application/json",
    ".f32": "application/octet-stream",
}
TERMINAL = {"succeeded", "failed", "cancelled"}
MODEL_DIR = Path(__file__).resolve().parents[2] / "models"


def upload_id(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


class Client:
    def __init__(self, port, pid, legacy=False):
        self.base = f"http://127.0.0.1:{port}/v1"
        self.port = port
        self.pid = pid
        self.legacy = legacy

    def call(self, method, path, data=None, media="application/json"):
        request = urllib.request.Request(
            self.base + path, data=data, method=method, headers={"Content-Type": media}
        )
        with urllib.request.urlopen(request, timeout=75) as reply:
            return reply.read()

    def json(self, method, path, body=None):
        data = None if body is None else json.dumps(body).encode()
        return json.loads(self.call(method, path, data))

    def health(self):
        return self.json("GET", "/health")

    def upload(self, file):
        data = Path(file).read_bytes()
        identifier = upload_id(data)
        self.call(
            "PUT",
            "/uploads/" + identifier,
            data,
            MEDIA_TYPES[Path(file).suffix.lower()],
        )
        return identifier

    def submit(self, job_id, request):
        if self.legacy:
            request = {key: value for key, value in request.items() if key != "formats"}
        return self.json("PUT", "/jobs/" + job_id, request)

    def wait(self, job, until=TERMINAL, timeline=None):
        """Appends each state seen to `timeline` as (seconds, status, fraction)."""
        start = time.monotonic()
        while True:
            if timeline is not None:
                timeline.append(
                    (time.monotonic() - start, job["status"], job.get("fraction"))
                )
            if job["status"] in until or job["status"] in TERMINAL:
                return job
            job = self.json(
                "GET", f"/jobs/{job['id']}?since={job['revision']}&waitMs=30000"
            )

    def log(self, job_id):
        body = self.call("GET", f"/jobs/{job_id}/log")
        try:
            records = json.loads(body)["records"]
        except (ValueError, KeyError, TypeError):
            return body.decode(errors="replace")
        return "".join(f"{record['message']}\n" for record in records)

    def cancel(self, job_id):
        return self.json("POST", f"/jobs/{job_id}/cancel")

    def run(self, job_id, request):
        job = self.wait(self.submit(job_id, request))
        if job["status"] != "succeeded":
            raise RuntimeError(job, self.log(job_id)[-4000:])
        return job

    def start_running(self, job_id, request):
        job = self.wait(self.submit(job_id, request), {"running"})
        if job["status"] != "running":
            raise RuntimeError(f"job became {job['status']} before running")
        return job

    def outputs(self, job):
        for output in job["outputs"]:
            if output["type"] == "images":
                items = [
                    (f"{output['name']}/{i}", item)
                    for i, item in enumerate(output["items"])
                ]
            else:
                items = [(output["name"], output)]
            for path, item in items:
                data = self.call("GET", f"/jobs/{job['id']}/outputs/{path}")
                assert hashlib.sha256(data).hexdigest() == item["sha256"]
                yield output, path, data


def legacy(binary):
    return (
        "Commands:"
        not in subprocess.run(
            [str(binary), "--help"], capture_output=True, text=True
        ).stdout
    )


def command(binary, backend, model_dirs):
    dirs = [arg for directory in model_dirs for arg in ("--model-dir", str(directory))]
    serve = [] if legacy(binary) else ["serve"]
    return [str(binary), *serve, "--backend", backend, *dirs]


def listening(proc, old=False):
    line = proc.stdout.readline()
    if not line:
        raise SystemExit(f"server exited before listening (status {proc.wait()})")
    return Client(json.loads(line)["port"], proc.pid, old)


def stop(proc):
    proc.stdin.close()
    try:
        return proc.wait(timeout=180)
    except BaseException:
        proc.kill()
        proc.wait()
        raise


@contextlib.contextmanager
def server(binary, backend, model_dirs, check=False):
    proc = subprocess.Popen(
        [*command(binary, backend, model_dirs), "--exit-on-stdin-eof"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
    )
    assert proc.stdin is not None
    try:
        yield listening(proc, legacy(binary))
    except BaseException:
        with contextlib.suppress(subprocess.TimeoutExpired):
            stop(proc)
        raise
    if stop(proc) != 0 and check:
        raise RuntimeError("server exited unsuccessfully")


def check_cuda(code):
    if code:
        raise RuntimeError(f"CUDA driver returned {code}")


def cuda_device():
    library = (
        "nvcuda.dll"
        if os.name == "nt"
        else ctypes.util.find_library("cuda") or "libcuda.so.1"
    )
    cuda = ctypes.CDLL(library)
    device = ctypes.c_int()
    check_cuda(cuda.cuInit(0))
    check_cuda(cuda.cuDeviceGet(ctypes.byref(device), 0))
    return cuda, device


def cuda_gpu_id():
    cuda, device = cuda_device()
    raw = (ctypes.c_ubyte * 16)()
    check_cuda(cuda.cuDeviceGetUuid(ctypes.byref(raw), device))
    return f"GPU-{uuid.UUID(bytes=bytes(raw))}"


@contextlib.contextmanager
def memory(pid, backend):
    gpu = cuda_gpu_id() if backend == "cuda" else None
    stop = threading.Event()
    peak = {}

    def measure():
        while not stop.is_set():
            try:
                status = Path(f"/proc/{pid}/status").read_text().splitlines()
                rss = next(
                    line.split()[1] for line in status if line.startswith("VmRSS:")
                )
                peak["rssBytes"] = max(peak.get("rssBytes", 0), int(rss) * 1024)
                if gpu is not None:
                    used = subprocess.check_output(
                        [
                            "nvidia-smi",
                            f"--id={gpu}",
                            "--query-gpu=memory.used",
                            "--format=csv,noheader,nounits",
                        ],
                        text=True,
                    )
                    peak["deviceUsedBytes"] = max(
                        peak.get("deviceUsedBytes", 0), int(used) * 1024**2
                    )
            except (ValueError, StopIteration, OSError, subprocess.CalledProcessError):
                pass
            stop.wait(0.5)

    monitor = threading.Thread(target=measure)
    monitor.start()
    try:
        yield peak
    finally:
        stop.set()
        monitor.join()


@contextlib.contextmanager
def reserve_cuda_memory(size):
    if not size:
        yield
        return
    cuda, device = cuda_device()
    ctx = ctypes.c_void_p()
    pointer = ctypes.c_uint64()
    check_cuda(cuda.cuDevicePrimaryCtxRetain(ctypes.byref(ctx), device))
    try:
        check_cuda(cuda.cuCtxPushCurrent_v2(ctx))
        try:
            check_cuda(cuda.cuMemAlloc_v2(ctypes.byref(pointer), ctypes.c_size_t(size)))
            try:
                check_cuda(cuda.cuMemsetD8_v2(pointer, 0, ctypes.c_size_t(size)))
                check_cuda(cuda.cuCtxSynchronize())
                yield
            finally:
                check_cuda(cuda.cuMemFree_v2(pointer))
        finally:
            check_cuda(cuda.cuCtxPopCurrent_v2(ctypes.byref(ctx)))
    finally:
        check_cuda(cuda.cuDevicePrimaryCtxRelease_v2(device))
