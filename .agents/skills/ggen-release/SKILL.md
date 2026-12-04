---
name: ggen-release
description: Cut a ggen release — the version commit, its tag, and the push that starts release.yml. Use when asked to release, cut, or tag a version, or on /ggen-release.
user-invocable: true
argument-hint: "<version>"
---

A release is one commit that moves the version, tagged `v<version>` and pushed with `main`; `release.yml` publishes the GitHub release from the tag. Done = the tag is pushed and the `release.yml` run on it is reported.

## Procedure

1. Start on a green `main` — clean tree, even with `origin/main`, and the latest `ci` run on `main` succeeded (`gh run list --branch main --workflow ci.yml --limit 1`).
2. The version is the human's — `$ARGUMENTS`, else ask.
3. Set `version` in `Cargo.toml`'s `[package]` and in `flake.nix`, then `cargo update --workspace --offline` for `Cargo.lock`. That is the whole diff; `clients/typescript/` keeps its own version.
4. Commit with the subject `🔮 Materialize v<version>` and no body.
5. Tag and push together — `git tag v<version> && git push origin main v<version>`. The workflow refuses a tag that is not on `main` or disagrees with `Cargo.toml`.
6. Report the URL of the `release.yml` run on the tag (`gh run list --workflow release.yml --branch v<version> --limit 1`) and `https://github.com/shiwano/ggen/releases/tag/v<version>`, where the release appears when the run finishes. Don't wait for it.

## Don't

- Don't tag a commit that is not the version commit.
- Don't write release notes — `release.yml` builds them from the subjects of the commits since the previous tag that touch what ships.
- Don't re-tag. A wrong release is a new version.
