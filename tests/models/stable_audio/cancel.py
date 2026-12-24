import argparse
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from client import MODEL_DIR, server
from compare import run


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--server", required=True)
    parser.add_argument("--model-dir", action="append")
    parser.add_argument("--backend", default="cpu")
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    args.model_dir = args.model_dir or [MODEL_DIR]
    example = (
        Path(__file__).resolve().parents[3]
        / "tests/requests/stable_audio-audio-generate.json"
    )
    spec = json.loads(example.read_text())
    report = {}
    with server(args.server, args.backend, args.model_dir) as client:
        report["before"] = run(client, "initial", spec)
        long = dict(spec, params=dict(spec["params"], duration=5, steps=100))
        client.start_running("interrupt", long)
        time.sleep(0.5)
        start = time.monotonic()
        assert client.cancel("interrupt")["status"] == "cancelled"
        report["after"] = run(client, "after", spec)
        report["recoverySeconds"] = time.monotonic() - start
        report["cancelled"] = client.json("GET", "/jobs/interrupt")["status"]
        assert report["after"]["sha256"] == report["before"]["sha256"]
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
