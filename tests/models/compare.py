import argparse
import hashlib
import json
import time
from pathlib import Path

from client import MODEL_DIR, memory, server


def run(client, name, request):
    start = time.monotonic()
    job = client.run(name, request)
    hashes = [hashlib.sha256(data).hexdigest() for _, _, data in client.outputs(job)]
    elapsed = time.monotonic() - start
    samples = [line for line in client.log(name).splitlines() if line.startswith("VRAM ")]
    return {"seconds": elapsed, "sha256": hashes, "loaded": client.health()["loaded"], "vram": samples}


def compare_sessions(binary, backend, model_dirs, a, b, uploads, report):
    result = {}
    for labels in [("first", "reused", "switch", "restored"), ("fresh",), ("fresh_switch",)]:
        with server(binary, backend, model_dirs) as client:
            for file in uploads:
                client.upload(file)
            for label in labels:
                with memory(client.pid, backend) as peak:
                    result[label] = run(client, label, b if label in ("switch", "fresh_switch") else a)
                result[label]["peakMemory"] = peak
                report.parent.mkdir(exist_ok=True, parents=True)
                report.write_text(json.dumps(result, indent=2) + "\n")
    return result


def mismatches(result):
    errors = []
    for label, reference in (("first", "fresh"), ("reused", "fresh"),
                             ("restored", "fresh"), ("switch", "fresh_switch")):
        if result[label]["sha256"] != result[reference]["sha256"]:
            errors.append(label)
        if result[label]["loaded"] is None or result[label]["loaded"] != result[reference]["loaded"]:
            errors.append(f"{label} loaded")
    if result["switch"]["loaded"] == result["first"]["loaded"]:
        errors.append("session did not switch")
    return errors


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--server", required=True)
    parser.add_argument("--backend", required=True)
    parser.add_argument("--model-dir", action="append")
    parser.add_argument("--request", type=Path, required=True)
    parser.add_argument("--switch", type=Path, required=True)
    parser.add_argument("--upload", type=Path, action="append", default=[])
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    args.model_dir = args.model_dir or [MODEL_DIR]
    a = json.loads(args.request.read_text())
    b = json.loads(args.switch.read_text())
    result = compare_sessions(args.server, args.backend, args.model_dir, a, b, args.upload, args.report)
    if errors := mismatches(result):
        raise SystemExit(", ".join(errors))


if __name__ == "__main__":
    main()
