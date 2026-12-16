import http.client
import io
import json
import tempfile
import unittest
import urllib.error
from datetime import datetime, timedelta, timezone
from email.message import Message
from email.utils import format_datetime
from pathlib import Path
from unittest import mock

from scripts.lib.clients import (
    check_client,
    check_release,
    cpp,
    csharp,
    fetch,
    go,
    java,
    php,
    python,
    ruby,
    rust,
    unity,
    unreal,
)


class ClientsTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.addCleanup(self.temp.cleanup)
        (self.root / "Cargo.toml").write_text('[package]\nversion = "0.2.0"\n')
        self.typescript("0.2.0", "0.2.0")

    def typescript(self, version, server):
        path = self.root / "clients/typescript/package.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({"name": "@shiwano/ggen", "version": version}))
        (path.parent / "src").mkdir(exist_ok=True)
        (path.parent / "src/version.ts").write_text(
            f'export const SERVER_VERSION = "{server}";\n'
        )

    def published(self, *versions):
        return lambda name: set(versions) if name == "@shiwano/ggen" else set()

    def test_release_moves_every_client(self):
        self.assertEqual(
            check_release(self.root, "v0.2.0", self.published("0.1.2")), []
        )
        self.typescript("0.2.0", "0.1.0")
        self.assertEqual(
            check_release(self.root, "v0.2.0", self.published()),
            [
                "clients/typescript is 0.2.0 for server 0.1.0; the release commit moves both to 0.2.0"
            ],
        )

    def test_release_patch_is_0(self):
        self.assertEqual(
            check_release(self.root, "v0.2.1", self.published()),
            ["v0.2.1 is not <major>.<minor>.0"],
        )

    def test_release_matches_the_server(self):
        (self.root / "Cargo.toml").write_text('[package]\nversion = "0.1.0"\n')
        self.assertEqual(
            check_release(self.root, "v0.2.0", self.published()),
            ["v0.2.0 does not match Cargo.toml version 0.1.0"],
        )

    def test_release_above_published_clients(self):
        self.assertEqual(
            check_release(self.root, "v0.2.0", self.published("0.2.0")),
            [
                "@shiwano/ggen 0.2.0 is already published; release a version above every client's"
            ],
        )

    def test_release_without_registry(self):
        self.assertEqual(
            check_release(self.root, "v0.2.0", self.published("0.2.0"), registry=False),
            [],
        )

    def test_release_refuses_unknown_client(self):
        (self.root / "clients/swift").mkdir()
        self.assertEqual(
            check_release(self.root, "v0.2.0", self.published()),
            ["clients/swift has no entry in scripts/lib/clients.py"],
        )

    def test_client_patch(self):
        self.typescript("0.2.1", "0.2.0")
        self.assertEqual(
            check_client(
                self.root, "clients/typescript/v0.2.1", self.published("0.2.0")
            ),
            [],
        )
        self.assertEqual(
            check_client(
                self.root, "clients/typescript/v0.2.1", self.published("0.2.1")
            ),
            ["@shiwano/ggen 0.2.1 is already published"],
        )

    def test_client_tag_that_is_the_release_skips_the_registry(self):
        self.typescript("0.2.1", "0.2.0")
        self.assertEqual(
            check_client(
                self.root,
                "clients/typescript/v0.2.1",
                self.published("0.2.1"),
                registry=False,
            ),
            [],
        )

    def test_client_tag_matches_package(self):
        self.assertEqual(
            check_client(self.root, "clients/typescript/v0.2.1", self.published()),
            [
                "clients/typescript/v0.2.1 does not match clients/typescript version 0.2.0"
            ],
        )
        self.assertEqual(
            check_client(self.root, "clients/swift/v0.2.0", self.published()),
            ["clients/swift has no entry in scripts/lib/clients.py"],
        )

    def test_client_keeps_server_major_and_minor(self):
        for version, server in (("0.3.0", "0.2.0"), ("0.1.2", "0.2.0")):
            self.typescript(version, server)
            self.assertEqual(
                len(
                    check_client(
                        self.root, f"clients/typescript/v{version}", self.published()
                    )
                ),
                1,
            )

    def test_ruby_reads_the_version_file(self):
        path = self.root / "clients/ruby/lib/ggen/version.rb"
        path.parent.mkdir(parents=True)
        path.write_text(
            'class GGen\n  VERSION = "0.1.4"\n  SERVER_VERSION = "0.1.3"\nend\n'
        )
        package = ruby(self.root)
        self.assertEqual(
            (package.name, package.version, package.server), ("ggen", "0.1.4", "0.1.3")
        )

    def test_go_reads_the_version_file(self):
        path = self.root / "clients/go/version.go"
        path.parent.mkdir(parents=True)
        path.write_text(
            'package ggen\n\nconst Version = "0.1.4"\n\nconst ServerVersion = "0.1.3"\n'
        )
        package = go(self.root)
        self.assertEqual(
            (package.name, package.version, package.server),
            ("github.com/shiwano/ggen/clients/go", "0.1.4", "0.1.3"),
        )

    def test_python_reads_the_version_file(self):
        path = self.root / "clients/python/src/ggen/_version.py"
        path.parent.mkdir(parents=True)
        path.write_text('__version__ = "0.1.4"\nSERVER_VERSION = "0.1.3"\n')
        package = python(self.root)
        self.assertEqual(
            (package.name, package.version, package.server),
            ("ggen-py", "0.1.4", "0.1.3"),
        )

    def test_rust_reads_the_manifest_and_the_version_file(self):
        path = self.root / "clients/rust/src/version.rs"
        path.parent.mkdir(parents=True)
        path.write_text(
            'pub const VERSION: &str = env!("CARGO_PKG_VERSION");\n\npub const SERVER_VERSION: &str = "0.1.3";\n'
        )
        (self.root / "clients/rust/Cargo.toml").write_text(
            '[package]\nname = "ggen-rs"\nversion = "0.1.4"\n'
        )
        package = rust(self.root)
        self.assertEqual(
            (package.name, package.version, package.server),
            ("ggen-rs", "0.1.4", "0.1.3"),
        )

    def test_csharp_reads_the_project_and_the_version_file(self):
        path = self.root / "clients/csharp/src/GGen/Version.cs"
        path.parent.mkdir(parents=True)
        path.write_text(
            'public static class GGenVersion\n{\n    public const string Server = "0.1.3";\n}\n'
        )
        (path.parent / "GGen.csproj").write_text(
            "<Project>\n  <PropertyGroup>\n    <Version>0.1.4</Version>\n  </PropertyGroup>\n</Project>\n"
        )
        package = csharp(self.root)
        self.assertEqual(
            (package.name, package.version, package.server), ("GGen", "0.1.4", "0.1.3")
        )

    def cpp_package(self, readme_version):
        path = self.root / "clients/cpp/include/ggen/version.hpp"
        path.parent.mkdir(parents=True)
        path.write_text(
            'namespace ggen {\n\ninline constexpr const char* version = "0.1.4";\n'
            'inline constexpr const char* server_version = "0.1.3";\n\n}  // namespace ggen\n'
        )
        (self.root / "clients/cpp/README.md").write_text(
            "FetchContent_Declare(ggen\n"
            f"  URL https://github.com/shiwano/ggen/archive/refs/tags/clients/cpp/v{readme_version}.tar.gz\n"
        )

    def test_cpp_reads_the_version_header(self):
        self.cpp_package("0.1.4")
        package = cpp(self.root)
        self.assertEqual(
            (package.name, package.version, package.server), ("ggen", "0.1.4", "0.1.3")
        )

    def test_cpp_readme_fetches_the_version(self):
        self.cpp_package("0.1.3")
        with self.assertRaisesRegex(
            ValueError, r"clients/cpp/README\.md does not fetch clients/cpp/v0\.1\.4"
        ):
            cpp(self.root)

    def java_package(self, readme_version):
        path = (
            self.root
            / "clients/java/src/main/java/io/github/shiwano/ggen/GGenVersion.java"
        )
        path.parent.mkdir(parents=True)
        path.write_text(
            'public final class GGenVersion {\n  public static final String VERSION = "0.1.4";\n\n'
            '  public static final String SERVER = "0.1.3";\n}\n'
        )
        (self.root / "clients/java/README.md").write_text(
            f'implementation("io.github.shiwano:ggen:{readme_version}")\n'
        )

    def test_java_reads_the_version_class(self):
        self.java_package("0.1.4")
        package = java(self.root)
        self.assertEqual(
            (package.name, package.version, package.server),
            ("io.github.shiwano:ggen", "0.1.4", "0.1.3"),
        )

    def test_java_readme_depends_on_the_version(self):
        self.java_package("0.1.3")
        with self.assertRaisesRegex(
            ValueError,
            r"clients/java/README\.md does not depend on io\.github\.shiwano:ggen:0\.1\.4",
        ):
            java(self.root)

    def test_unity_reads_the_package_and_the_csharp_server(self):
        path = self.root / "clients/csharp/src/GGen/Version.cs"
        path.parent.mkdir(parents=True)
        path.write_text(
            'public static class GGenVersion\n{\n    public const string Server = "0.1.3";\n}\n'
        )
        (path.parent / "GGen.csproj").write_text(
            "<Project>\n  <PropertyGroup>\n    <Version>0.1.3</Version>\n  </PropertyGroup>\n</Project>\n"
        )
        (self.root / "clients/unity").mkdir(parents=True)
        (self.root / "clients/unity/package.json").write_text(
            '{"name": "io.github.shiwano.ggen.unity", "version": "0.1.4"}\n'
        )
        package = unity(self.root)
        self.assertEqual(
            (package.name, package.version, package.server),
            ("io.github.shiwano.ggen.unity", "0.1.4", "0.1.3"),
        )

    def test_unreal_reads_the_plugin_and_the_cpp_server(self):
        self.cpp_package("0.1.4")
        (self.root / "clients/unreal").mkdir(parents=True)
        (self.root / "clients/unreal/GGen.uplugin").write_text(
            '{"VersionName": "0.1.4"}\n'
        )
        package = unreal(self.root)
        self.assertEqual(
            (package.name, package.version, package.server), ("GGen", "0.1.4", "0.1.3")
        )

    def test_php_reads_the_version_file(self):
        path = self.root / "clients/php/src/Version.php"
        path.parent.mkdir(parents=True)
        path.write_text(
            "<?php\n\nnamespace GGen;\n\nfinal class Version\n{\n    public const SERVER = '0.1.3';\n}\n"
        )
        package = php(self.root)
        self.assertEqual(
            (package.name, package.version, package.server),
            ("shiwano/ggen", "0.1.3", "0.1.3"),
        )

    def test_php_has_no_client_tag(self):
        self.assertEqual(
            check_client(self.root, "clients/php/v0.1.3", self.published()),
            [
                "clients/php is released by the server tag v<version>, not clients/php/v0.1.3"
            ],
        )


def http_error(code, retry_after=None, body=b"", **extra):
    headers = Message()
    if retry_after is not None:
        headers["Retry-After"] = retry_after
    for key, value in extra.items():
        headers[key.replace("_", "-")] = value
    return urllib.error.HTTPError(
        "https://example.test", code, "", headers, io.BytesIO(body)
    )


class FetchTest(unittest.TestCase):
    def fetch(self, *answers, **kwargs):
        sleeps = []
        with mock.patch(
            "scripts.lib.clients.urllib.request.urlopen", side_effect=answers
        ) as urlopen:
            result = fetch("https://example.test", sleep=sleeps.append, **kwargs)
        return result, sleeps, urlopen

    def test_retries_a_transient_error(self):
        body, sleeps, _ = self.fetch(
            http_error(429, "7"),
            http_error(403, body=b"You have exceeded a secondary rate limit"),
            http_error(429),
            http_error(503),
            io.BytesIO(b"ok"),
        )
        self.assertEqual((body, sleeps), (b"ok", [7.0, 120.0, 240.0, 40.0]))

    def test_does_not_retry_a_forbidden(self):
        with self.assertRaises(urllib.error.HTTPError):
            self.fetch(
                http_error(403, body=b"Resource not accessible"), io.BytesIO(b"ok")
            )

    def test_waits_until_an_http_date(self):
        at = datetime.now(timezone.utc) + timedelta(seconds=60)
        _, sleeps, _ = self.fetch(
            http_error(503, format_datetime(at, usegmt=True)), io.BytesIO(b"ok")
        )
        self.assertAlmostEqual(sleeps[0], 60, delta=2)

    def test_waits_until_the_rate_limit_resets(self):
        reset = int(datetime.now(timezone.utc).timestamp()) + 60
        _, sleeps, _ = self.fetch(
            http_error(403, X_RateLimit_Remaining="0", X_RateLimit_Reset=str(reset)),
            io.BytesIO(b"ok"),
        )
        self.assertAlmostEqual(sleeps[0], 61, delta=2)

    def test_stops_on_a_wait_too_long(self):
        with self.assertRaisesRegex(RuntimeError, "asks to wait 3600 s"):
            self.fetch(http_error(429, "3600"))

    def test_retries_a_dropped_connection(self):
        body, sleeps, _ = self.fetch(
            http.client.RemoteDisconnected(""),
            http.client.IncompleteRead(b""),
            io.BytesIO(b"ok"),
        )
        self.assertEqual((body, sleeps), (b"ok", [5.0, 10.0]))

    def test_missing_is_none(self):
        body, sleeps, _ = self.fetch(http_error(404))
        self.assertEqual((body, sleeps), (None, []))

    def test_raises_a_lasting_error(self):
        with self.assertRaises(urllib.error.HTTPError):
            self.fetch(*[http_error(503) for _ in range(5)])

    def test_does_not_retry_other_errors(self):
        with self.assertRaises(urllib.error.HTTPError):
            self.fetch(http_error(400), io.BytesIO(b"ok"))

    def test_sends_the_headers(self):
        _, _, urlopen = self.fetch(
            io.BytesIO(b"ok"), headers={"Authorization": "Bearer t"}
        )
        self.assertEqual(
            urlopen.call_args.args[0].unredirected_hdrs, {"Authorization": "Bearer t"}
        )


if __name__ == "__main__":
    unittest.main()
