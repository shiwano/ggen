import json
import os
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ["cases.json", "sessions.json", "binaries.json", "runpod.json"]
LANGUAGES = [
    "cpp",
    "csharp",
    "go",
    "java",
    "php",
    "python",
    "ruby",
    "rust",
    "typescript",
]
SUFFIXES = {".cpp", ".cs", ".go", ".java", ".php", ".py", ".rb", ".rs", ".ts"}
IGNORED = {"node_modules", "vendor", "build", "bin", "obj", "target", "dist"}


def keys(fixture):
    found = set()
    for case in json.loads((ROOT / "tests/conformance" / fixture).read_text())["cases"]:
        for entry in [case, *case.get("steps", [])]:
            found |= set(entry)
            if isinstance(entry.get("expect"), dict):
                found |= set(entry["expect"])
    return found - {"name"}


def runners(language, fixture):
    files = []
    for directory, names, children in os.walk(ROOT / "clients" / language):
        names[:] = [n for n in names if n not in IGNORED and not n.startswith(".")]
        for child in children:
            path = Path(directory, child)
            if path.suffix in SUFFIXES and fixture in path.read_text(
                encoding="utf-8", errors="replace"
            ):
                files.append(path)
    return files


def handles(source, key):
    k = re.escape(key)
    return (
        re.search(rf"[\"']{k}[\"']|\.{k}\b|\{{[^}}]*\b{k}\b[^}}]*\}}\s*=[^=]", source)
        is not None
    )


class ConformanceTest(unittest.TestCase):
    def test_every_client_runs_every_fixture_and_reads_its_keys(self):
        for fixture in FIXTURES:
            fixture_keys = keys(fixture)
            for language in LANGUAGES:
                with self.subTest(fixture=fixture, language=language):
                    files = runners(language, fixture)
                    self.assertTrue(
                        files, f"no test of clients/{language} reads {fixture}"
                    )
                    source = "\n".join(f.read_text(encoding="utf-8") for f in files)
                    missing = sorted(k for k in fixture_keys if not handles(source, k))
                    self.assertEqual(
                        missing,
                        [],
                        f"clients/{language} never reads these keys of {fixture}",
                    )


if __name__ == "__main__":
    unittest.main()
