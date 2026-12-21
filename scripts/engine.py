import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SUBMODULES = {
    "sd.cpp": "engines/stable-diffusion.cpp",
    "audio.cpp": "engines/audio.cpp",
    "imaging.cpp": "engines/imaging.cpp",
}


def git(*args: str, cwd: Path = ROOT, stderr=None) -> str:
    return subprocess.run(
        ["git", *args],
        cwd=cwd,
        check=True,
        stdout=subprocess.PIPE,
        stderr=stderr,
        text=True,
    ).stdout.strip()


def web_url(url: str) -> str:
    url = re.sub(r"^(?:ssh://)?git@github\.com[:/]", "https://github.com/", url)
    return url.removesuffix(".git")


def repo_name(url: str) -> str:
    return "/".join(re.split(r"[/:]", web_url(url))[-2:])


def readme_line(name: str, url: str, ref: str, rev: str) -> str:
    repo = web_url(url)
    return f"- [{name}]({repo}) at [`{ref}`]({repo}/tree/{rev})"


def update_readme(text: str, line: str) -> str:
    name = line.split("]", 1)[0]
    lines = text.split("\n")
    matches = [i for i, current in enumerate(lines) if current.startswith(name + "](")]
    if len(matches) != 1:
        raise ValueError(f"README.md has {len(matches)} lines for {name[3:]}")
    lines[matches[0]] = line
    return "\n".join(lines)


def update_build_rs(text: str, version: str) -> str:
    return re.sub(r'-DAUDIOCPP_VERSION=[^"]*', f"-DAUDIOCPP_VERSION={version}", text)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", required=True, choices=SUBMODULES)
    parser.add_argument("--ref", required=True)
    parser.add_argument("--url")
    args = parser.parse_args()
    if not args.ref:
        parser.error("--ref must not be empty")

    path = SUBMODULES[args.engine]
    submodule = ROOT / path
    readme = ROOT / "README.md"
    build_rs = ROOT / "build.rs"
    files = [path, "README.md"]
    if args.url:
        files.append(".gitmodules")
    if args.engine == "audio.cpp":
        files.append("build.rs")

    if git("status", "--porcelain", "--", *files[1:]):
        sys.exit(f"{', '.join(files[1:])} must have no uncommitted changes")

    if args.url:
        git("submodule", "set-url", path, args.url)
    git("fetch", "--tags", cwd=submodule)
    git("checkout", args.ref, cwd=submodule)
    git("submodule", "update", "--init", "--recursive", cwd=submodule)

    if args.engine == "audio.cpp":
        version = git("describe", "--tags", "--match", "v*", "--always", cwd=submodule)
        build_rs.write_text(update_build_rs(build_rs.read_text(), version))

    url = git("config", "-f", ".gitmodules", f"submodule.{path}.url")
    rev = git("rev-parse", "HEAD", cwd=submodule)
    try:
        ref = git(
            "describe",
            "--tags",
            "--exact-match",
            cwd=submodule,
            stderr=subprocess.DEVNULL,
        )
    except subprocess.CalledProcessError:
        ref = rev[:12]
    line = readme_line(Path(path).name, url, ref, rev)
    readme.write_text(update_readme(readme.read_text(), line))

    subject = (
        f"Switch {args.engine} to {repo_name(args.url)} at"
        if args.url
        else f"Update {args.engine} to"
    )
    subprocess.run(
        ["git", "commit", *files, "-m", f"engine: {subject} {args.ref}"],
        cwd=ROOT,
        check=True,
    )


if __name__ == "__main__":
    main()
