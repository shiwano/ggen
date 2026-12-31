import re
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PLUGINS = {"unity", "unreal"}
# How each language starts a process, its sources, and the files that may do it.
STARTS = {
    "cpp": (
        r"\bposix_spawnp?\(|\bCreateProcess[AW]?\(|\bpopen\(|\bsystem\(|\bexec[lv]",
        "src",
        {"process_posix.cpp", "process_windows.cpp"},
    ),
    "csharp": (r"\bProcess\.Start\(|\bProcessStartInfo\b", "src", {"Processes.cs"}),
    "go": (r"\bexec\.Command|\bos\.StartProcess\(", ".", {"child.go"}),
    "java": (r"\bProcessBuilder\(|\bgetRuntime\(\)\.exec", "src/main", {"Child.java"}),
    "php": (
        r"(?<![\w>:])(proc_open|popen|exec|shell_exec|system|passthru|pcntl_exec)\(",
        "src",
        {"Child.php"},
    ),
    "python": (
        r"\bsubprocess\.(Popen|run|call|check_\w+)\(|\bcreate_subprocess_|\bos\.(system|spawn|exec)",
        "src",
        {"_child.py", "_binary.py"},
    ),
    "ruby": (
        r"\bOpen3\.|\bProcess\.spawn\b|\bIO\.popen\b|(?<![\w.])(spawn|system|exec)\(",
        "lib",
        {"child.rb"},
    ),
    "rust": (r"\bCommand::new\(", "src", {"child.rs"}),
    "typescript": (r"\bchild_process\b", "src", {"child.ts", "binary.ts"}),
}


def sources(language, directory):
    listed = subprocess.run(
        ["git", "ls-files", "-co", "--exclude-standard", directory],
        cwd=ROOT / "clients" / language,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    for name in listed.splitlines():
        path = ROOT / "clients" / language / name
        test = "tests" in Path(name).parts or path.stem.endswith("_test")
        if path.is_file() and not test and path.suffix != ".md":
            yield path


class ClientProcessesTest(unittest.TestCase):
    def test_every_client_is_covered(self):
        clients = {path.name for path in (ROOT / "clients").iterdir() if path.is_dir()}
        self.assertEqual(clients - PLUGINS, set(STARTS))

    def test_a_client_starts_processes_in_one_place(self):
        for language, (start, directory, allowed) in STARTS.items():
            with self.subTest(language):
                starting = {
                    path.name
                    for path in sources(language, directory)
                    if re.search(start, path.read_text(encoding="utf-8"))
                }
                self.assertEqual(starting, allowed)


if __name__ == "__main__":
    unittest.main()
