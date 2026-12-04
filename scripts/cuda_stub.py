import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path


def imports(dll):
    listing = subprocess.check_output(["dumpbin", "/imports", dll], text=True, errors="replace")
    section = re.search(r"^\s+nvcuda\.dll\s*$(.*?)(?=^\s+\S+\.dll\s*$|^\s+Summary)", listing, re.I | re.M | re.S)
    return set(re.findall(r"^\s+[0-9A-F]+\s+(cu\w+)\s*$", section.group(1), re.M)) if section else set()


def main():
    archive, output = Path(sys.argv[1]), Path(sys.argv[2])
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        with zipfile.ZipFile(archive) as packed:
            packed.extractall(temp)
        names = sorted(set().union(*(imports(dll) for dll in Path(temp).rglob("*.dll"))))
    if not names:
        raise RuntimeError(f"{archive}: nothing imports nvcuda.dll")
    source = output / "nvcuda.c"
    source.write_text("".join(f"__declspec(dllexport) int {name}(void) {{ return 34; }}\n" for name in names))
    subprocess.run(["cl", "/nologo", "/LD", source.name, "/Fe:nvcuda.dll"], cwd=output, check=True)
    print(f"nvcuda.dll stub: {len(names)} functions")


main()
