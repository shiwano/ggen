import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ERRORS = {"nvcuda.dll": 34, "amdhip64_7.dll": 100}
STRINGS = {"hipGetErrorName", "hipGetErrorString"}


def imports(dll, driver):
    listing = subprocess.check_output(["dumpbin", "/imports", dll], text=True, errors="replace")
    section = re.search(rf"^\s+{re.escape(driver)}\s*$(.*?)(?=^\s+\S+\.dll\s*$|^\s+Summary)", listing,
                        re.I | re.M | re.S)
    return set(re.findall(r"^\s+[0-9A-F]+\s+(\w+)\s*$", section.group(1), re.M)) if section else set()


def main():
    archive, output, driver = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        with zipfile.ZipFile(archive) as packed:
            packed.extractall(temp)
        names = sorted(set().union(*(imports(dll, driver) for dll in Path(temp).rglob("*.[de][lx][le]"))))
    if not names:
        raise RuntimeError(f"{archive}: nothing imports {driver}")
    stem = Path(driver).stem
    source = output / f"{stem}.c"
    source.write_text("".join(
        f'__declspec(dllexport) const char *{name}(void) {{ return "{driver} stub"; }}\n' if name in STRINGS
        else f"__declspec(dllexport) int {name}(void) {{ return {ERRORS[driver]}; }}\n" for name in names))
    subprocess.run(["cl", "/nologo", "/LD", source.name, f"/Fe:{driver}"], cwd=output, check=True)
    print(f"{driver} stub: {len(names)} functions")


main()
