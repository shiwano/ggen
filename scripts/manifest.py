import argparse
import hashlib
import json
import os
import re
import sys
import urllib.request
from pathlib import Path

NAME = re.compile(r"ggen-(?P<key>[a-z0-9_]+-[a-z0-9_]+-[a-z]+)\.zip")


def write(dist, version, repo):
    archives = {}
    for archive in sorted(dist.glob("ggen-*.zip")):
        key = NAME.fullmatch(archive.name)["key"]
        digest = archive.with_suffix(".zip.sha256").read_text().split()[0]
        archives[key] = {
            "url": f"https://github.com/{repo}/releases/download/v{version}/{archive.name}",
            "sha256": digest,
            "size": archive.stat().st_size,
        }
    if not archives:
        raise FileNotFoundError(f"{dist}/ggen-*.zip")
    manifest = {"version": version, "archives": archives}
    (dist / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")


class DropAuthorization(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        request = super().redirect_request(req, fp, code, msg, headers, newurl)
        if request is not None:
            request.remove_header("Authorization")
        return request


def github(url, token, accept="application/vnd.github+json"):
    request = urllib.request.Request(url, headers={"Accept": accept, "Authorization": f"Bearer {token}"})
    return urllib.request.build_opener(DropAuthorization).open(request, timeout=60)


def draft_assets(repo, tag, token):
    page = 1
    while True:
        with github(f"https://api.github.com/repos/{repo}/releases?per_page=100&page={page}", token) as response:
            releases = json.load(response)
        if not releases:
            raise LookupError(f"no draft release {tag} in {repo}")
        for release in releases:
            if release["draft"] and release["tag_name"] == tag:
                return {asset["name"]: asset["url"] for asset in release["assets"]}
        page += 1


def verify(path, draft=None, repo=None):
    manifest = json.loads(Path(path).read_text())
    if draft:
        token = os.environ["GH_TOKEN"]
        assets = draft_assets(repo, draft, token)

        def open_archive(entry):
            name = entry["url"].rsplit("/", 1)[1]
            if name not in assets:
                raise LookupError(f"{name} is not an asset of {draft}")
            return github(assets[name], token, "application/octet-stream")
    else:

        def open_archive(entry):
            return urllib.request.urlopen(entry["url"], timeout=60)

    failed = False
    for key, entry in manifest["archives"].items():
        digest = hashlib.sha256()
        size = 0
        with open_archive(entry) as response:
            while chunk := response.read(1 << 20):
                digest.update(chunk)
                size += len(chunk)
        if digest.hexdigest() != entry["sha256"] or size != entry["size"]:
            print(f"{key}: {entry['url']} does not match the manifest", file=sys.stderr)
            failed = True
        else:
            print(f"{key}: ok")
    if failed:
        sys.exit(1)


def main():
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest="command", required=True)
    writer = commands.add_parser("write")
    writer.add_argument("dist", type=Path)
    writer.add_argument("--version", required=True)
    writer.add_argument("--repo", required=True)
    verifier = commands.add_parser("verify")
    verifier.add_argument("manifest")
    verifier.add_argument("--draft", metavar="TAG", help="check the assets of this draft release instead of the URLs")
    verifier.add_argument("--repo")
    args = parser.parse_args()
    if args.command == "write":
        write(args.dist, args.version, args.repo)
    else:
        verify(args.manifest, args.draft, args.repo)


if __name__ == "__main__":
    main()
