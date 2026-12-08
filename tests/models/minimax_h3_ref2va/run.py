import argparse
import hashlib
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from client import MODEL_DIR, server


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--server", required=True)
    parser.add_argument("--backend", default="cuda")
    parser.add_argument("--model-dir", default=MODEL_DIR)
    parser.add_argument("--output-dir", required=True, type=Path)
    args = parser.parse_args()
    here = Path(__file__).resolve().parent
    request = json.loads((here.parent / "cases/minimax_h3_ref2va/image.json").read_text())
    media = here.parent / "media"
    args.output_dir.mkdir(parents=True, exist_ok=True)
    marker = "reusing MiniMax-H3 reference image latent"
    with server(args.server, args.backend, [args.model_dir]) as client:
        original = {"upload": client.upload(media / "reference.png")}
        alternate = {"upload": client.upload(media / "krea2-image.png")}
        report = {}
        for name, reference in [("first", original), ("reused", original), ("other", alternate),
                                ("restored", original)]:
            request["inputs"]["images"] = [reference]
            start = time.monotonic()
            job = client.run(name, request)
            (_, _, png), = client.outputs(job)
            log = client.log(name)
            report[name] = {"seconds": time.monotonic() - start, "sha256": hashlib.sha256(png).hexdigest(),
                            "reference": reference,
                            "cacheLog": [line for line in log.splitlines() if marker in line]}
            if name == "first":
                (args.output_dir / "r2i.png").write_bytes(png)
            (args.output_dir / "run.json").write_text(json.dumps(report, indent=2) + "\n")
        assert report["first"]["sha256"] == report["reused"]["sha256"] == report["restored"]["sha256"]
        assert report["first"]["sha256"] != report["other"]["sha256"]
        assert report["reused"]["cacheLog"] and report["restored"]["cacheLog"]


if __name__ == "__main__":
    main()
