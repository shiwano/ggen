# AGENTS.md

## Design Policy

**The binary is the whole install.** No feature needs an interpreter, a helper process or an install step.

**One request runs one model.** A request carries resolved inputs and never names another job; chaining and retries are the caller's.

**Nothing drifts.** An operation's schema, its defaults and the sha256 of its default weights ship in the binary, and on the same machine a job gives the same bytes on a reused session as on a fresh server.

**Engines are upstream's.** Sources under `engines/` are never edited here; what a C API lacks is added upstream and pulled in.

## Commits

The subject is `<scope>: ` followed by an imperative sentence. The body states what holds after the change, in the present tense, then what made it necessary when that is not evident; it never lists files or narrates the work. Its lines wrap at 80 characters.

The scope is `engine` for a change to `engines/`, whatever else it touches, the directory name for a change to one `clients/<language>`, and `ggen` for everything else.

A PR's title and description become the squash commit's subject and body.

## Common Commands

```sh
make test BACKEND=<backend>                  # model-independent tests
make format [CHECK=1]                        # rustfmt; CHECK=1 only checks
make lint                                    # clippy; a warning fails
make build BACKEND=<backend>                 # target/release/ggen
make openapi                                 # regenerate openapi.json and the clients' generated files
make licenses                                # regenerate licenses/crates.txt
make image BACKEND=<backend>                 # container image from dist/'s archive, loaded into $CONTAINER
make image-check BACKEND=<backend>           # make image, then start it and check auth, health and SIGTERM
make image-clean                             # remove the downloaded archives and this version's image tars and loaded images
```

`BACKEND` is `cpu`, `cuda`, `rocm`, `vulkan` or `metal`, defaulting to the direnv dev shell's backend; `make build`, `make test` and `make ab` fail on another backend. `make image` takes `cpu` or `cuda`, `ARCH` `amd64` or `arm64` (defaulting to the machine's), and the release build's archive in `dist/`, which the dev shell cannot build; without one, it downloads HEAD's from its release or from a successful `workflow_dispatch` run of `release.yml`; `CONTAINER` is `docker`, or `podman` when there is no `docker`. In `clients/typescript/`, `npm test` starts `target/debug/ggen`, so run `cargo build` first.

## Architecture Notes

### Operations

A **family** is a model, named after its engine's name for it (`krea2`, `qwen_image2_1`); an **operation** is what it does (`image.generate`, `audio.speech`); a **variant** is another upstream checkpoint of the family, trained for another task or data, or not distilled where the default is, whose inputs may differ from the default's (`ref2va`, `matting`, `base`). The kind is `<family>[:<variant>]/<operation>`. A new version of a model is a new family (`zonos2`, `zonos3`); updated weights of the same version replace the default weights. Each kind is one `src/operations/<name>.json`, registered in `src/operations/registry.rs`. `validate` checks the request, with the rules of one family in `src/operations/rules.rs`; `src/server/media.rs` checks the uploads it references.

`openapi.json` is generated: the job request bodies from the registry, everything else from `src/openapi_base.json`. So is `docs/operations/`, one page per family from the registry. After changing the API or the registry, run `make openapi`.

### Errors

An error that reaches a job or a response is a `crate::error::Error` carrying a `Code`; `Code::http_status` gives its HTTP status. `tests/conventions.rs` fails on an error code or an error body written by hand outside `src/error.rs`, and on `Error::invalid` under `src/ffi/` or in `src/codec.rs` and `src/codec/vorbis.rs`, whose readers also run after load; an input that only the engine can reject uses `Error::rejected_after_load`.

### Jobs and sessions

The caller chooses the job ID, and it is the idempotency key: resubmitting one before the job expires never runs the job twice.

A **session** is an engine context loaded for one model configuration. Queued jobs that can reuse the loaded session run first, then by submission order (`src/server/jobs.rs`). `Session` (`src/session.rs`) is the one boundary to the engines; the model-independent tests inject their own through `Jobs::with_loader`.

### Probe

`probe/` is the `ggen-probe` crate: the backends a machine can run, found through its drivers without loading an engine. `ggen devices` prints the same list. A ROCm device counts only if its gfx target is in `probe/rocm-targets`, the list the release builds for, and on Windows only if the driver's `amdhip64_7.dll`, the HIP runtime the release links, finds it. A CUDA device counts only if its driver supports the major version in `probe/cuda-version` and its compute capability is at least the lowest in `probe/cuda-targets`, `probe/cuda-version-arm64` and `probe/cuda-targets-arm64` on arm64; the release builds with that toolkit for those targets.

## Real-model Verification

A change to real-model behavior needs an A/B run against the merge base, with `tests/models/out/report.md` pasted into the PR:

```sh
make ab BACKEND=<backend> [MODEL_DIR=<dir>] [BASE=main] [CASES="<family> <family>/<case>"] [FRESH_BASE=1]
```

The merge base is built in the worktree `target/ab-base`. On CUDA and CPU, its results are reused from `tests/models/out` while its build, the request and the environment stay the same; `FRESH_BASE=1` reruns them; use it when comparing times or memory. `CASES=cross-engine` compares the switches between each pair of engines with fresh servers. On CUDA, `RESERVE_MIB=512` reserves 512 MiB throughout the A/B run.

`tests/models/compare.py` compares session reuse, a configuration switch and a fresh server; `tests/models/run.py` runs a single request. Both take `--server target/release/ggen`.

`MODEL_DIR` and the scripts' `--model-dir` default to `models/` at the repository root, which is ignored by git.
