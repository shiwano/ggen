import argparse
import json
import time
from pathlib import Path

from client import MEDIA_TYPES, MODEL_DIR, memory, server


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--server", required=True)
    parser.add_argument("--backend", required=True)
    parser.add_argument("--model-dir", action="append")
    parser.add_argument("--request", type=Path, required=True)
    parser.add_argument("--upload", type=Path, action="append", default=[])
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    args.model_dir = args.model_dir or [MODEL_DIR]
    request = json.loads(args.request.read_text())
    extensions = {media: suffix for suffix, media in MEDIA_TYPES.items()}
    with server(args.server, args.backend, args.model_dir) as client, memory(client.pid, args.backend) as peak:
        for file in args.upload:
            client.upload(file)
        started = time.monotonic()
        job = client.run("regression", request)
        elapsed = time.monotonic() - started
        args.output_dir.mkdir(parents=True, exist_ok=True)
        for output, path, data in client.outputs(job):
            if output["type"] == "images":
                name = f"{output['name']}-{int(path.split('/')[1]):06d}"
            else:
                name = output["name"]
            (args.output_dir / (name + extensions[output["mediaType"]])).write_bytes(data)
        report = {"request": request, "seconds": elapsed, "peakMemory": peak, "outputs": job["outputs"],
                  "health": client.health()}
        (args.output_dir / "run.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
