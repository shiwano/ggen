import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path

from build_archive import platform_name


def main():
    env = os.environ.copy()
    suffix = ".exe" if os.name == "nt" else ""
    if os.name == "nt":
        env["RUSTFLAGS"] = f"{env.get('RUSTFLAGS', '')} -C target-feature=+crt-static".strip()
    command = ["cargo", "build", "--release", "--locked", "-p", "ggen-probe", "--message-format=json-render-diagnostics"]
    messages = subprocess.check_output(command, text=True, env=env)
    built, = [Path(r["executable"]) for r in map(json.loads, messages.splitlines())
              if r.get("executable") and r["target"]["name"] == "ggen-probe"]
    devices = json.loads(subprocess.check_output([str(built)], timeout=60))["devices"]
    if not devices or devices[-1]["backend"] != "cpu":
        raise RuntimeError(f"unexpected devices: {devices}")
    licenses = subprocess.check_output([str(built), "licenses"], timeout=60).decode()
    if not licenses.startswith("ggen\n====\n"):
        raise RuntimeError("ggen-probe licenses does not start with ggen's license")
    target = Path("dist", f"ggen-probe-{platform_name()}{suffix}")
    target.parent.mkdir(exist_ok=True)
    shutil.copy2(built, target)
    with target.open("rb") as stream:
        checksum = hashlib.file_digest(stream, "sha256").hexdigest()
    Path(f"{target}.sha256").write_text(f"{checksum}  {target.name}\n")


if __name__ == "__main__":
    main()
