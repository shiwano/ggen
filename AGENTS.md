# AGENTS.md

## Design Policy

**The server holds no state between requests.** A request carries resolved inputs, and the caller owns job IDs, dependencies between jobs and retries. The job ID is the idempotency key; resubmitting one before the job expires never runs the job twice.

**A reused session leaves no trace.** A job run on a session another job loaded must produce what a fresh server produces.

**Reject before generating.** An unsupported operation or an invalid input is a validation error at submission, never a failure after weights load.

**Engine sources under `engines/` are never edited here.** The server calls each engine through its C API only; what the C API lacks is added upstream and pulled in.

## Commits

The subject is `<scope>: ` followed by an imperative sentence. The body states what holds after the change, in the present tense, then what made it necessary when that is not evident; it is where the reason lives, and never lists files or narrates the work.

The scope is `engine` for `engines/`, the directory name for `clients/<language>`, and `ggen` for everything else.

A commit that bumps `[package].version` in `Cargo.toml` has the subject `🔮 Materialize v<version>` and no body; it moves every package under `clients/`, and the server version each runs, to the same version. One that bumps only the patch of a package under `clients/<language>` has `🔮 Materialize <language> v<version>` and no body. A PR's title and description become the squash commit's subject and body.

## Common Commands

```sh
make test BACKEND=<backend>                  # model-independent tests
make format [CHECK=1]                        # rustfmt; CHECK=1 only checks
make lint                                    # clippy; a warning fails
make build BACKEND=<backend>                 # target/release/ggen
make openapi                                 # regenerate openapi.json and the TypeScript client
```

`BACKEND` is `cpu`, `cuda`, `rocm`, `vulkan` or `metal`, defaulting to the direnv dev shell's backend; `make build`, `make test` and `make ab` fail on another backend. In `clients/typescript/`, `npm test` starts `target/debug/ggen`, so run `cargo build` first.

## Architecture Notes

### Operations

A **family** is a model line (`krea2`, `minimax_h3`); an **operation** is what it does (`image.generate`, `audio.speech`). Each pair is one `src/operations/<name>.json`, registered in `src/operations/registry.rs`. `validate` checks the request, with the rules of one family in `src/operations/rules.rs`; `src/server/media.rs` checks the uploads it references.

Adding an operation takes the schema and its registration, the mapping to engine options in `src/ffi/`, a request in `examples/requests/`, and a real-model case in `tests/models/cases/<family>/`.

`openapi.json` is generated: the job request bodies from the registry, everything else from `src/openapi_base.json`. After changing the API or the registry, run `make openapi`.

### Errors

An error that reaches a job or a response is a `crate::error::Error` carrying a `Code`; `Code::http_status` gives its HTTP status. `tests/conventions.rs` fails on an error code or an error body written by hand outside `src/error.rs`, and on `Error::invalid` under `src/ffi/`; an input that only the engine can reject uses `Error::rejected_after_load`.

### Jobs and sessions

A **session** is an engine context loaded for one model configuration. Queued jobs that can reuse the loaded session run first, then by submission order (`src/server/jobs.rs`). `Session` (`src/session.rs`) is the one boundary to the engines; the model-independent tests inject their own through `Jobs::with_loader`.

### Probe

`probe/` is the `ggen-probe` crate: the backends a machine can run, found through its drivers without loading an engine. `ggen devices` prints the same list. A ROCm device counts only if its gfx target is in `probe/rocm-targets`, the list the release builds for.

## Real-model Verification

A change to real-model behavior needs an A/B run against the merge base, with `tests/models/out/report.md` pasted into the PR:

```sh
make ab BACKEND=<backend> [MODEL_DIR=<dir>] [BASE=main] [CASES="<family> <family>/<case>"]
```

The merge base is built in the worktree `target/ab-base`. `CASES=cross-engine/stable_audio-krea2` compares both engine switches with fresh
servers. On CUDA, `RESERVE_MIB=512` reserves 512 MiB throughout the A/B run.

`tests/models/compare.py` compares session reuse, a configuration switch and a fresh server; `tests/models/run.py` runs a single request. Both take `--server target/release/ggen`.

`MODEL_DIR` and the scripts' `--model-dir` default to `models/` at the repository root, which is ignored by git.
