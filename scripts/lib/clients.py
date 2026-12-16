import email.utils
import http.client
import json
import os
import re
import ssl
import subprocess
import time
import tomllib
import urllib.error
import urllib.request
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import Callable

VERSION = re.compile(r"(\d+)\.(\d+)\.(\d+)")


@dataclass(frozen=True)
class Package:
    name: str
    version: str
    server: str


def typescript(root: Path) -> Package:
    package = json.loads(
        (root / "clients/typescript/package.json").read_text(encoding="utf-8")
    )
    source = (root / "clients/typescript/src/version.ts").read_text(encoding="utf-8")
    server = re.search(r'^export const SERVER_VERSION = "([^"]+)";', source, re.M)
    if server is None:
        raise ValueError("clients/typescript/src/version.ts lacks SERVER_VERSION")
    return Package(package["name"], package["version"], server[1])


def ruby(root: Path) -> Package:
    source = (root / "clients/ruby/lib/ggen/version.rb").read_text(encoding="utf-8")
    version = re.search(r'^\s*VERSION = "([^"]+)"', source, re.M)
    server = re.search(r'^\s*SERVER_VERSION = "([^"]+)"', source, re.M)
    if version is None or server is None:
        raise ValueError(
            "clients/ruby/lib/ggen/version.rb lacks VERSION or SERVER_VERSION"
        )
    return Package("ggen", version[1], server[1])


def go(root: Path) -> Package:
    source = (root / "clients/go/version.go").read_text(encoding="utf-8")
    version = re.search(r'^const Version = "([^"]+)"', source, re.M)
    server = re.search(r'^const ServerVersion = "([^"]+)"', source, re.M)
    if version is None or server is None:
        raise ValueError("clients/go/version.go lacks Version or ServerVersion")
    return Package("github.com/shiwano/ggen/clients/go", version[1], server[1])


def python(root: Path) -> Package:
    source = (root / "clients/python/src/ggen/_version.py").read_text(encoding="utf-8")
    version = re.search(r'^__version__ = "([^"]+)"', source, re.M)
    server = re.search(r'^SERVER_VERSION = "([^"]+)"', source, re.M)
    if version is None or server is None:
        raise ValueError(
            "clients/python/src/ggen/_version.py lacks __version__ or SERVER_VERSION"
        )
    return Package("ggen-py", version[1], server[1])


def rust(root: Path) -> Package:
    manifest = tomllib.loads(
        (root / "clients/rust/Cargo.toml").read_text(encoding="utf-8")
    )
    source = (root / "clients/rust/src/version.rs").read_text(encoding="utf-8")
    server = re.search(r'^pub const SERVER_VERSION: &str = "([^"]+)";', source, re.M)
    if server is None:
        raise ValueError("clients/rust/src/version.rs lacks SERVER_VERSION")
    return Package("ggen-rs", manifest["package"]["version"], server[1])


def csharp(root: Path) -> Package:
    project = (root / "clients/csharp/src/GGen/GGen.csproj").read_text(encoding="utf-8")
    source = (root / "clients/csharp/src/GGen/Version.cs").read_text(encoding="utf-8")
    version = re.search(r"<Version>([^<]+)</Version>", project)
    server = re.search(r'^\s*public const string Server = "([^"]+)";', source, re.M)
    if version is None or server is None:
        raise ValueError(
            "clients/csharp lacks <Version> in GGen.csproj or Server in Version.cs"
        )
    return Package("GGen", version[1], server[1])


def cpp(root: Path) -> Package:
    source = (root / "clients/cpp/include/ggen/version.hpp").read_text(encoding="utf-8")
    version = re.search(
        r'^inline constexpr const char\* version = "([^"]+)";', source, re.M
    )
    server = re.search(
        r'^inline constexpr const char\* server_version = "([^"]+)";', source, re.M
    )
    if version is None or server is None:
        raise ValueError(
            "clients/cpp/include/ggen/version.hpp lacks version or server_version"
        )
    readme = (root / "clients/cpp/README.md").read_text(encoding="utf-8")
    fetched = re.search(r"/tags/clients/cpp/v([^/]+)\.tar\.gz", readme)
    if fetched is None or fetched[1] != version[1]:
        raise ValueError(
            f"clients/cpp/README.md does not fetch clients/cpp/v{version[1]}"
        )
    return Package("ggen", version[1], server[1])


def java(root: Path) -> Package:
    path = "clients/java/src/main/java/io/github/shiwano/ggen/GGenVersion.java"
    source = (root / path).read_text(encoding="utf-8")
    version = re.search(
        r'^\s*public static final String VERSION = "([^"]+)";', source, re.M
    )
    server = re.search(
        r'^\s*public static final String SERVER = "([^"]+)";', source, re.M
    )
    if version is None or server is None:
        raise ValueError(f"{path} lacks VERSION or SERVER")
    readme = (root / "clients/java/README.md").read_text(encoding="utf-8")
    dependency = re.search(r'"io\.github\.shiwano:ggen:([^"]+)"', readme)
    if dependency is None or dependency[1] != version[1]:
        raise ValueError(
            f"clients/java/README.md does not depend on io.github.shiwano:ggen:{version[1]}"
        )
    return Package("io.github.shiwano:ggen", version[1], server[1])


def unity(root: Path) -> Package:
    package = json.loads(
        (root / "clients/unity/package.json").read_text(encoding="utf-8")
    )
    return Package(package["name"], package["version"], csharp(root).server)


def unreal(root: Path) -> Package:
    plugin = json.loads(
        (root / "clients/unreal/GGen.uplugin").read_text(encoding="utf-8")
    )
    return Package("GGen", plugin["VersionName"], cpp(root).server)


def php(root: Path) -> Package:
    source = (root / "clients/php/src/Version.php").read_text(encoding="utf-8")
    server = re.search(r"^\s*public const SERVER = '([^']+)';", source, re.M)
    if server is None:
        raise ValueError("clients/php/src/Version.php lacks SERVER")
    return Package("shiwano/ggen", server[1], server[1])


def unpublished(name: str) -> set[str]:
    return set()


def git_tags_published(name: str) -> set[str]:
    prefix = "refs/tags/clients/cpp/v"
    listed = subprocess.run(
        ["git", "ls-remote", "--tags", "origin", prefix + "*"],
        cwd=Path(__file__).resolve().parents[2],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return {
        line.split(prefix, 1)[1].removesuffix("^{}")
        for line in listed.splitlines()
        if prefix in line
    }


TRANSIENT = {403, 429, 500, 502, 503, 504}
ATTEMPTS = 5
MAX_WAIT = 300.0


def fetch(
    url: str,
    missing: tuple[int, ...] = (404,),
    headers: dict[str, str] | None = None,
    sleep: Callable[[float], None] = time.sleep,
) -> bytes | None:
    for attempt in range(ATTEMPTS):
        try:
            request = urllib.request.Request(url)
            for key, value in (headers or {}).items():
                request.add_unredirected_header(key, value)
            with urllib.request.urlopen(request, timeout=30) as response:
                return response.read()
        except urllib.error.HTTPError as error:
            with error:
                if error.code in missing:
                    return None
                delay = transient_wait(error, attempt)
                if delay is None or attempt == ATTEMPTS - 1:
                    raise
                if delay > MAX_WAIT:
                    raise RuntimeError(
                        f"{url} answered {error.code} and asks to wait {delay:.0f} s"
                    ) from error
        except (OSError, http.client.HTTPException) as error:
            reason = getattr(error, "reason", None)
            if attempt == ATTEMPTS - 1 or isinstance(
                reason, ssl.SSLCertVerificationError
            ):
                raise
            delay = 5.0 * 2**attempt
        sleep(delay)
    raise AssertionError("unreachable")


def transient_wait(error: urllib.error.HTTPError, attempt: int) -> float | None:
    if error.code not in TRANSIENT:
        return None
    told = told_wait(error.headers)
    if told is not None:
        return told
    if error.code == 403:
        try:
            body = error.read()
        except (OSError, http.client.HTTPException):
            body = b"rate limit"
        if b"rate limit" not in body.lower():
            return None
    if error.code in (403, 429):
        return min(60.0 * 2**attempt, MAX_WAIT)
    return 5.0 * 2**attempt


def told_wait(headers) -> float | None:
    now = datetime.now(timezone.utc)
    header = (headers.get("Retry-After") or "").strip()
    if re.fullmatch(r"[0-9]+", header):
        return float(header)
    if header:
        try:
            at = email.utils.parsedate_to_datetime(header)
        except (TypeError, ValueError):
            at = None
        if at is not None:
            if at.tzinfo is None:
                at = at.replace(tzinfo=timezone.utc)
            return max((at - now).total_seconds(), 0.0)
    reset = (headers.get("X-RateLimit-Reset") or "").strip()
    if headers.get("X-RateLimit-Remaining") == "0" and re.fullmatch(r"[0-9]+", reset):
        return max(int(reset) - now.timestamp(), 0.0) + 1.0
    return None


def github_headers() -> dict[str, str]:
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if os.environ.get("GITHUB_ACTIONS") != "true" or not token:
        return {}
    return {"Authorization": f"Bearer {token}"}


def unreal_published(name: str) -> set[str]:
    prefix = "clients/unreal/v"
    versions = set()
    page = 1
    while True:
        url = f"https://api.github.com/repos/shiwano/ggen/releases?per_page=100&page={page}"
        body = fetch(url, missing=(), headers=github_headers())
        assert body is not None
        releases = json.loads(body)
        if not releases:
            return versions
        versions |= {
            r["tag_name"].removeprefix(prefix)
            for r in releases
            if r["tag_name"].startswith(prefix) and not r.get("draft")
        }
        page += 1


def npm_published(name: str) -> set[str]:
    body = fetch("https://registry.npmjs.org/" + name.replace("/", "%2F"))
    return set() if body is None else set(json.loads(body).get("versions", {}))


def rubygems_published(name: str) -> set[str]:
    body = fetch(f"https://rubygems.org/api/v1/versions/{name}.json")
    return set() if body is None else {v["number"] for v in json.loads(body)}


def pypi_published(name: str) -> set[str]:
    body = fetch(f"https://pypi.org/pypi/{name}/json")
    return set() if body is None else set(json.loads(body).get("releases", {}))


def go_published(name: str) -> set[str]:
    body = fetch(f"https://proxy.golang.org/{name}/@v/list", missing=(404, 410))
    if body is None:
        return set()
    return {
        line.strip().removeprefix("v")
        for line in body.decode().splitlines()
        if line.strip()
    }


def crates_published(name: str) -> set[str]:
    body = fetch(f"https://index.crates.io/{name[:2]}/{name[2:4]}/{name}")
    if body is None:
        return set()
    return {
        json.loads(line)["vers"] for line in body.decode().splitlines() if line.strip()
    }


def nuget_published(name: str) -> set[str]:
    body = fetch(f"https://api.nuget.org/v3-flatcontainer/{name.lower()}/index.json")
    return set() if body is None else set(json.loads(body)["versions"])


def maven_published(name: str) -> set[str]:
    group, artifact = name.split(":")
    body = fetch(
        f"https://repo1.maven.org/maven2/{group.replace('.', '/')}/{artifact}/maven-metadata.xml"
    )
    if body is None:
        return set()
    return set(re.findall(r"<version>([^<]+)</version>", body.decode()))


CLIENTS: dict[str, tuple[Callable[[Path], Package], Callable[[str], set[str]]]] = {
    "typescript": (typescript, npm_published),
    "ruby": (ruby, rubygems_published),
    "go": (go, go_published),
    "python": (python, pypi_published),
    "rust": (rust, crates_published),
    "csharp": (csharp, nuget_published),
    "cpp": (cpp, git_tags_published),
    "java": (java, maven_published),
    "unity": (unity, npm_published),
    "unreal": (unreal, unreal_published),
    "php": (php, unpublished),
}

# Released by the server's tag v<version> alone.
SERVER_TAGGED = {"php"}


def languages(root: Path) -> list[str]:
    return sorted(path.name for path in (root / "clients").iterdir() if path.is_dir())


def on_main(root: Path, commit: str) -> bool:
    return (
        subprocess.run(
            ["git", "merge-base", "--is-ancestor", commit, "origin/main"], cwd=root
        ).returncode
        == 0
    )


def check_release(
    root: Path, tag: str, published=None, registry: bool = True
) -> list[str]:
    if not tag.startswith("v"):
        return [f"{tag} is not a server tag v<version>"]
    version = tag[1:]
    parsed = VERSION.fullmatch(version)
    if parsed is None or parsed[3] != "0":
        return [f"{tag} is not <major>.<minor>.0"]
    errors = []
    server = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    if server["package"]["version"] != version:
        errors.append(
            f"{tag} does not match Cargo.toml version {server['package']['version']}"
        )
    for language in languages(root):
        if language not in CLIENTS:
            errors.append(f"clients/{language} has no entry in scripts/lib/clients.py")
            continue
        read, published_in = CLIENTS[language]
        package = read(root)
        if package.version != version or package.server != version:
            errors.append(
                f"clients/{language} is {package.version} for server {package.server}; "
                f"the release commit moves both to {version}"
            )
        elif registry and version in (published or published_in)(package.name):
            errors.append(
                f"{package.name} {version} is already published; release a version above every client's"
            )
    return errors


def check_client(
    root: Path, tag: str, published=None, registry: bool = True
) -> list[str]:
    match = re.fullmatch(r"clients/([^/]+)/v(.+)", tag)
    if match is None:
        return [f"{tag} is not a client tag clients/<language>/v<version>"]
    language, version = match.groups()
    if language not in CLIENTS:
        return [f"clients/{language} has no entry in scripts/lib/clients.py"]
    if language in SERVER_TAGGED:
        return [
            f"clients/{language} is released by the server tag v<version>, not {tag}"
        ]
    read, published_in = CLIENTS[language]
    package = read(root)
    if package.version != version:
        return [f"{tag} does not match clients/{language} version {package.version}"]
    client, server = VERSION.fullmatch(version), VERSION.fullmatch(package.server)
    if client is None or server is None:
        return [
            f"clients/{language} is {version} for server {package.server}; both are <major>.<minor>.<patch>"
        ]
    if client.groups()[:2] != server.groups()[:2] or int(client[3]) < int(server[3]):
        return [
            f"clients/{language} {version} must keep the major and minor of server {package.server} "
            "and a patch not below it"
        ]
    if registry and version in (published or published_in)(package.name):
        return [f"{package.name} {version} is already published"]
    return []
