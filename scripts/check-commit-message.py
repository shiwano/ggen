import argparse
import os
import subprocess
import sys
import tomllib
from pathlib import Path

from lib.commit_message import check_commit_message, strip_git_comments


def git(*args):
    result = subprocess.run(
        ["git", *args], capture_output=True, encoding="utf-8", errors="replace"
    )
    return result.stdout if result.returncode == 0 else None


def version_at(revision):
    if revision is None:
        return None
    text = git("show", f"{revision}:Cargo.toml")
    if text is None:
        return None
    package = tomllib.loads(text.removeprefix("\ufeff")).get("package")
    version = package.get("version") if isinstance(package, dict) else None
    return version if isinstance(version, str) else None


def changed_paths(*args):
    output = git(*args, "--name-only", "--no-renames")
    return output.splitlines() if output else []


def amends_root(message):
    if git("rev-parse", "--verify", "--quiet", "HEAD^") is not None:
        return False
    head = git("log", "-1", "--format=%B", "HEAD")
    return head is not None and head.strip() == message.strip()


def check(message, at, before, paths):
    return check_commit_message(
        message, version=version_at(at), previous_version=version_at(before), paths=paths
    )


def main():
    parser = argparse.ArgumentParser()
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--file", type=Path)
    modes.add_argument("--pull-request", action="store_true")
    args = parser.parse_args()

    if args.file is not None:
        message = strip_git_comments(args.file.read_text(encoding="utf-8-sig", errors="replace"))
        before = None if amends_root(message) else "HEAD"
        errors = check(message, "", before, changed_paths("diff", "--cached"))
    else:
        title = os.environ.get("PR_TITLE", "")
        body = os.environ.get("PR_BODY", "").strip()
        message = f"{title}\n\n{body}" if body else title
        # GitHub checks out a merge commit with the base as its first parent.
        errors = check(message, "HEAD", "HEAD^1", changed_paths("diff", "HEAD^1", "HEAD"))

    if errors:
        for error in errors:
            print(f"check-commit-message: {error}", file=sys.stderr)
        print("check-commit-message: see Commits in AGENTS.md", file=sys.stderr)
        return 1
    print("check-commit-message: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
