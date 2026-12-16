# Adapted from konte under the MIT License (see ../lib/konte-LICENSE).
import unittest

from scripts.lib.commit_message import (
    check_commit_message,
    commit_scope,
    strip_git_comments,
)

SUBJECT = "ggen: Reuse the loaded model for queued jobs"
BODY = "Jobs that use the loaded model run first.\nThe worker keeps the session between jobs."


class CommitMessageTest(unittest.TestCase):
    def test_subject_and_prose_body(self):
        self.assertEqual(check_commit_message(SUBJECT), [])
        self.assertEqual(check_commit_message(f"{SUBJECT}\n\n{BODY}\n"), [])

    def test_message_with_utf8_bom(self):
        self.assertEqual(check_commit_message(f"\ufeff{SUBJECT}\n\n{BODY}"), [])

    def test_pull_request_suffix(self):
        self.assertEqual(check_commit_message("ggen: " + "A" * 66 + " (#123)"), [])
        self.assertEqual(len(check_commit_message("ggen: " + "A" * 67 + " (#123)")), 1)

    def test_invalid_subjects(self):
        for subject in (
            "fix: name the refused host",
            "feat(preview)!: Name the refused host",
            "Name the refused host",
            "ggen: name the refused host",
            "ggen: Name the refused host.",
            "ggen: Name the refused host ✨",
            "ggen: Name " + "x" * 62,
            "ggen: fix: Name the refused host",
            "swift: Retry polling",
        ):
            with self.subTest(subject=subject):
                self.assertEqual(len(check_commit_message(subject)), 1)

    def test_invalid_bodies(self):
        for message in (
            f"{SUBJECT}\nA browser gets a 403.",
            f"{SUBJECT}\n\n{BODY}\n\nCo-Authored-By: Agent <a@example.com>",
            f"{SUBJECT}\n\nGenerated with an agent",
            f"{SUBJECT}\n\n{BODY}\n\nClaude-Session: https://claude.ai/code/session_01ABC",
            f"{SUBJECT}\n\n{BODY}\n\nhttps://claude.ai/code/session_01ABC",
        ):
            with self.subTest(message=message):
                self.assertEqual(len(check_commit_message(message)), 1)

    def test_free_form_body(self):
        body = (
            "## Summary\n\n- "
            + "word " * 20
            + "✨\n\n```\nmake ab\n```\n\nA link to `claude.ai/code/session_` fails."
        )
        self.assertEqual(check_commit_message(f"{SUBJECT}\n\n{body}"), [])

    def test_pull_request_line_endings(self):
        message = f"{SUBJECT}\n\n{BODY}".replace("\n", "\r\n")
        self.assertEqual(check_commit_message(message), [])

    def test_git_authored_subjects(self):
        for subject in (
            "fixup! Name the refused host",
            "squash! x",
            "Merge branch 'main' into fix/x",
        ):
            with self.subTest(subject=subject):
                self.assertEqual(check_commit_message(subject), [])

    def test_scoped_subjects(self):
        for subject in (
            "engine: Update sd.cpp to master-123-abcdef0",
            "typescript: Retry polling after a dropped connection",
            'Revert "ggen: Reuse the loaded model"',
        ):
            with self.subTest(subject=subject):
                self.assertEqual(check_commit_message(subject), [])

    def test_scope_paths(self):
        sd = ["engines/stable-diffusion.cpp"]
        client = ["clients/typescript/src/client.ts"]
        php = ["clients/php/src/Client.php"]
        for subject, paths in (
            ("engine: Update sd.cpp", sd),
            ("engine: Switch sd.cpp to a fork", [".gitmodules", *sd]),
            ("engine: Update both engines", [*sd, "engines/audio.cpp"]),
            ("engine: Fetch libvpx from its mirror", [".gitmodules"]),
            ("engine: Update sd.cpp", [*sd, "src/ffi/image.rs"]),
            ("engine: Update sd.cpp", [*sd, "README.md"]),
            ("typescript: Retry polling", client),
            (
                "typescript: Check the kinds in CI",
                [".github/workflows/ci.yml", *client],
            ),
            (
                "typescript: Publish with provenance",
                [".github/workflows/release-typescript.yml"],
            ),
            (
                "php: Add the PHP client",
                [*php, "composer.json", "README.md", ".github/workflows/release.yml"],
            ),
            ("php: Autoload from the repository root", ["composer.json"]),
            ("ggen: Cache the CI build", [".github/workflows/ci.yml"]),
            ("ggen: Tag only the released clients", [".github/workflows/release.yml"]),
            ("ggen: Regenerate the client types", ["src/openapi.rs", *client]),
            ("ggen: Share a conformance case", [*client, *php]),
            ("ggen: Reuse the loaded model", ["src/server/jobs.rs"]),
            ('Revert "engine: Update sd.cpp"', sd),
            ("engine: Update sd.cpp", []),
        ):
            with self.subTest(subject=subject, paths=paths):
                self.assertEqual(check_commit_message(subject, paths=paths), [])

    def test_invalid_scope_paths(self):
        sd = ["engines/stable-diffusion.cpp"]
        for subject, paths in (
            ("engine: Update sd.cpp", ["clients/typescript/src/client.ts"]),
            ("ggen: Patch the diffusion engine", sd),
            ("ggen: Track the engine submodules", [".gitmodules"]),
            ("ggen: Retry polling", ["clients/typescript/src/client.ts"]),
            ("ggen: Add the PHP client", ["clients/php/src/Client.php", "README.md"]),
            ("ggen: Update the diffusion engine", [*sd, "src/ffi/image.rs"]),
            (
                "typescript: Regenerate the types",
                ["src/openapi.rs", "clients/typescript/src/openapi.ts"],
            ),
            ("typescript: Publish the server", [".github/workflows/release.yml"]),
            ("typescript: Check the kinds in CI", [".github/workflows/ci.yml"]),
            (
                "php: Retry polling",
                ["clients/php/src/Client.php", "clients/ruby/lib/ggen.rb"],
            ),
            ('Revert "ggen: Patch the diffusion engine"', sd),
        ):
            with self.subTest(subject=subject, paths=paths):
                self.assertEqual(len(check_commit_message(subject, paths=paths)), 1)

    def test_commit_scope(self):
        self.assertEqual(commit_scope(["README.md", "flake.nix"]), "ggen")
        self.assertEqual(commit_scope(["clients/go/client.go", "Makefile"]), "go")
        self.assertEqual(
            commit_scope(
                [".agents/skills/ggen-engine-update/SKILL.md", "clients/go/client.go"]
            ),
            "go",
        )
        self.assertEqual(
            commit_scope(["tests/docs.rs", "clients/java/build.gradle.kts"]), "java"
        )
        self.assertEqual(
            commit_scope(["Cargo.toml", "clients/rust/src/lib.rs"]), "ggen"
        )
        self.assertEqual(
            commit_scope(
                ["engines/audio.cpp", "src/ffi/sound.rs", "clients/go/client.go"]
            ),
            "engine",
        )

    def test_long_revert_subject(self):
        self.assertEqual(check_commit_message('Revert "ggen: ' + "A" * 72 + '"'), [])

    def test_release_subject(self):
        self.assertEqual(
            check_commit_message("🔮 Materialize v0.1.2", version="0.1.2"), []
        )
        self.assertEqual(
            check_commit_message("🔮 Materialize v0.1.2 (#12)", version="0.1.2"), []
        )
        self.assertEqual(check_commit_message("🔮 Materialize v0.1.2"), [])

    def test_version_changes(self):
        moved = {"version": "0.1.2", "previous_version": "0.1.1"}
        self.assertEqual(check_commit_message("🔮 Materialize v0.1.2", **moved), [])
        self.assertEqual(
            check_commit_message("Bump the version to 0.1.2", **moved),
            [
                'Cargo.toml moves to v0.1.2 — the subject is "🔮 Materialize v0.1.2", with no body'
            ],
        )
        held = {"version": "0.1.2", "previous_version": "0.1.2"}
        self.assertEqual(len(check_commit_message("🔮 Materialize v0.1.2", **held)), 1)
        self.assertEqual(check_commit_message("ggen: Bump nothing", **held), [])

    def test_client_release(self):
        paths = [
            "clients/typescript/package.json",
            "clients/typescript/package-lock.json",
        ]
        self.assertEqual(
            check_commit_message("🔮 Materialize typescript v0.1.3", paths=paths), []
        )
        held = {"version": "0.1.2", "previous_version": "0.1.2"}
        self.assertEqual(
            check_commit_message(
                "🔮 Materialize typescript v0.1.3", paths=paths, **held
            ),
            [],
        )
        for message, kwargs in (
            ("🔮 Materialize typescript v0.1.3", {"paths": ["Cargo.toml"]}),
            ("🔮 Materialize engine v0.1.3", {}),
            ("🔮 Materialize ggen v0.1.3", {}),
            (
                "🔮 Materialize typescript v0.1.3",
                {"version": "0.1.3", "previous_version": "0.1.2"},
            ),
            (
                "🔮 Materialize typescript v0.1.3\n\nThe preview names the refused host.",
                {},
            ),
        ):
            with self.subTest(message=message, kwargs=kwargs):
                self.assertEqual(len(check_commit_message(message, **kwargs)), 1)

    def test_invalid_releases(self):
        for message in (
            "🔮 Materialize v0.1.3",
            "🔮 The second materialization",
            "🔮 Materialize v0.1.2\n\nThe preview names the refused host.",
        ):
            with self.subTest(message=message):
                self.assertEqual(len(check_commit_message(message, version="0.1.2")), 1)

    def test_git_comments_and_scissors(self):
        message = "\n".join(
            (
                SUBJECT,
                "",
                "# Please enter the commit message for your changes.",
                "# ------------------------ >8 ------------------------",
                "diff --git a/x b/x",
                "- removed",
            )
        )
        self.assertEqual(check_commit_message(strip_git_comments(message)), [])
