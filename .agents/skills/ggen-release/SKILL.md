---
name: ggen-release
description: Cut a ggen release — the version commit, its tag, and the push that starts release.yml. Use when asked to release, cut, or tag a version, or on /ggen-release.
user-invocable: true
argument-hint: "<version>"
---

A release is one commit that moves the version, tagged `v<version>` and pushed with `main`; `release.yml` publishes the GitHub release from the tag, then tags the same commit `clients/<language>/v<version>` for every client but PHP, which Packagist takes from `v<version>`, and starts each one's publish workflow on that tag. Done = the tag is pushed and the `release.yml` run on it is reported.

## Procedure

1. Start on a green `main` — clean tree, even with `origin/main`, and the latest `ci` run on `main` succeeded (`gh run list --branch main --workflow ci.yml --limit 1`).
2. The version is the human's — `$ARGUMENTS`, else ask. It moves the minor or the major, its patch is 0, and it must be above the version of every package under `clients/`; if it is not, say so and stop.
3. Set `version` in `Cargo.toml`'s `[package]` and in `flake.nix`, then `cargo update --workspace --offline` for `Cargo.lock`. Set the same version, and the server version it runs, in every package under `clients/` — for TypeScript, `npm version <version> --no-git-tag-version` and `SERVER_VERSION` in `clients/typescript/src/version.ts`; for Ruby, `VERSION` and `SERVER_VERSION` in `clients/ruby/lib/ggen/version.rb`; for Go, `Version` and `ServerVersion` in `clients/go/version.go`; for Python, `__version__` and `SERVER_VERSION` in `clients/python/src/ggen/_version.py`; for Rust, `version` in `clients/rust/Cargo.toml` with `cargo update -p ggen-rs --offline` there for its `Cargo.lock`, and `SERVER_VERSION` in `clients/rust/src/version.rs`; for C#, `<Version>` in `clients/csharp/src/GGen/GGen.csproj` and `Server` in `clients/csharp/src/GGen/Version.cs`; for C++, `version` and `server_version` in `clients/cpp/include/ggen/version.hpp` and the tag in the `FetchContent_Declare` URL of `clients/cpp/README.md`; for Java, `VERSION` and `SERVER` in `clients/java/src/main/java/io/github/shiwano/ggen/GGenVersion.java` and the version in the dependency of `clients/java/README.md`; for PHP, `SERVER` in `clients/php/src/Version.php`; for Unity, `version` in `clients/unity/package.json`; for Unreal, `VersionName` in `clients/unreal/GGen.uplugin`. That is the whole diff.
4. Commit with the subject `🔮 Materialize v<version>` and no body.
5. Run `python3 scripts/clients.py check v<version>`. If a registry already has the version, say so and stop without pushing; fix any other failure with `git commit --amend` and run it again.
6. Tag and push together — `git tag v<version> && git push origin main v<version>`. The workflow refuses a tag that is not on `main`, disagrees with `Cargo.toml` or a client's versions, or names a version a registry already has.
7. Report the URL of the `release.yml` run on the tag (`gh run list --workflow release.yml --branch v<version> --limit 1`) and `https://github.com/shiwano/ggen/releases/tag/v<version>`, where the release appears when the run finishes. Don't wait for it.

## Don't

- Don't tag a commit that is not the version commit.
- Don't write release notes — `release.yml` builds them from the subjects of the commits since the previous tag that touch what ships.
- Don't re-tag. A wrong release is a new version.
