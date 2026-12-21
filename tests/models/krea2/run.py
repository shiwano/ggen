import argparse
import hashlib
import json
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from client import MODEL_DIR, command, listening, memory, server


def run_job(client, job_id, request):
    start = time.monotonic()
    job = client.run(job_id, request)
    ((_, _, image),) = client.outputs(job)
    return image, time.monotonic() - start


def cancel_running(client, request):
    client.start_running("interrupt", request)
    job = client.cancel("interrupt")
    if job["status"] != "cancelled" or job["outputs"]:
        raise RuntimeError(job)


def kill_parent(server_args, request):
    supervisor = subprocess.Popen(
        [
            sys.executable,
            "-c",
            "import subprocess,sys; sys.exit(subprocess.call(sys.argv[1:]))",
            *server_args,
        ],
        stdout=subprocess.PIPE,
    )
    try:
        client = listening(supervisor)
        client.start_running("restart", request)
    finally:
        supervisor.kill()
        supervisor.wait()
    deadline = time.monotonic() + 120
    while time.monotonic() < deadline:
        try:
            with socket.create_connection(("127.0.0.1", client.port), timeout=1):
                pass
        except ConnectionRefusedError:
            return
        time.sleep(0.2)
    raise RuntimeError("server still listening after parent exit")


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--server", required=True)
    parser.add_argument("--model-dir", action="append")
    parser.add_argument("--backend", required=True)
    parser.add_argument("--output-dir", required=True, type=Path)
    args = parser.parse_args()
    args.model_dir = args.model_dir or [MODEL_DIR]
    args.output_dir.mkdir(exist_ok=True, parents=True)
    example = (
        Path(__file__).resolve().parents[3]
        / "examples/requests/krea2-image-generate.json"
    )
    request = json.loads(example.read_text())
    registry = json.loads(
        (example.parents[2] / "src/operations/krea2.json").read_text()
    )
    request["components"] = {k: v["default"] for k, v in registry["components"].items()}
    report = {}
    weights = {}
    for name, component in request["components"].items():
        path = next(
            Path(d) / component["file"]
            for d in args.model_dir
            if (Path(d) / component["file"]).is_file()
        )
        with path.open("rb") as stream:
            weights[name] = hashlib.file_digest(stream, "sha256").hexdigest()
    report["weights"] = weights
    alias_dir = tempfile.TemporaryDirectory()
    alias_file = Path(alias_dir.name) / "configuration-b.safetensors"
    original_vae = next(
        Path(root) / request["components"]["vae"]["file"]
        for root in args.model_dir
        if (Path(root) / request["components"]["vae"]["file"]).is_file()
    )
    shutil.copyfile(original_vae, alias_file)
    components_b = dict(request["components"], vae={"file": alias_file.name})
    config_b = dict(request, components=components_b)
    dirs = [*args.model_dir, alias_dir.name]
    kill_parent(command(args.server, args.backend, dirs), request)
    report["parentExitWhileRunning"] = True
    for fresh in [False, True]:
        label = "fresh" if fresh else "reused"
        with (
            server(args.server, args.backend, dirs, check=True) as client,
            memory(client.pid, args.backend) as peak,
        ):
            if not fresh:
                a = dict(
                    request, inputs=dict(request["inputs"], prompt="A red umbrella.")
                )
                image_a, elapsed_a = run_job(client, "a", a)
                report["a"] = {"seconds": elapsed_a, "sha256": sha256(image_a)}
                cancel_running(client, a)
            image, elapsed = run_job(client, "b", request)
            (args.output_dir / f"{label}.png").write_bytes(image)
            report[label] = {
                "seconds": elapsed,
                "sha256": sha256(image),
                "health": client.health(),
            }
            if not fresh:
                run_job(client, "configuration-b", config_b)
                changed = client.health()["loaded"]
                if changed == report[label]["health"]["loaded"]:
                    raise RuntimeError("configuration did not change")
                switched, elapsed = run_job(client, "configuration-a-again", request)
                report["afterSwitch"] = {
                    "seconds": elapsed,
                    "sha256": sha256(switched),
                    "intermediateConfiguration": changed,
                }
                report["afterUnloadHealth"] = client.json("POST", "/unload")
                if report["afterUnloadHealth"]["loaded"] is not None:
                    raise RuntimeError("model still loaded after unload")
                unloaded, elapsed = run_job(client, "after-unload", request)
                report["afterUnload"] = {"seconds": elapsed, "sha256": sha256(unloaded)}
                (args.output_dir / "after-unload.png").write_bytes(unloaded)
                client.start_running("restart", request)
            else:
                recovered, seconds = run_job(client, "restart", request)
                report["restarted"] = {"seconds": seconds, "sha256": sha256(recovered)}
        report[label]["peakMemory"] = peak
    alias_dir.cleanup()
    report["request"] = request
    (args.output_dir / "run.json").write_text(json.dumps(report, indent=2) + "\n")
    assert (
        len(
            {
                report[k]["sha256"]
                for k in ["fresh", "reused", "afterUnload", "afterSwitch", "restarted"]
            }
        )
        == 1
    )


if __name__ == "__main__":
    main()
