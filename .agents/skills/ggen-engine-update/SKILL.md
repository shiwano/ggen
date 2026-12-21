---
name: ggen-engine-update
description: Update an engine submodule (sd.cpp, audio.cpp or imaging.cpp) under engines/ to a new upstream ref and adapt ggen to it. Use when bumping an engine, pulling in an upstream fix or a C API addition, or on /ggen-engine-update.
user-invocable: true
argument-hint: "<sd.cpp|audio.cpp|imaging.cpp> [ref]"
---

Move one engine to a new upstream ref. Done = one PR titled `engine: ` that holds the engine commit and any `ggen` follow-up commit, builds, passes the tests, and has an A/B report. Commit on the current branch.

## Refs

| `ENGINE`      | Submodule                      | Upstream                                                                      | Ref            |
| ------------- | ------------------------------ | ----------------------------------------------------------------------------- | -------------- |
| `sd.cpp`      | `engines/stable-diffusion.cpp` | [leejet/stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) | `master-*` tag |
| `audio.cpp`   | `engines/audio.cpp`            | [0xShug0/audio.cpp](https://github.com/0xShug0/audio.cpp)                     | release tag    |
| `imaging.cpp` | `engines/imaging.cpp`          | [shiwano/imaging.cpp](https://github.com/shiwano/imaging.cpp)                 | main commit    |

A fix needed before the next release is pinned by commit hash, on upstream main or on a fork that carries it. The pinned commit must never be force-pushed away from the repository the submodule URL names.

## Procedure

1. Pick the ref; with no ref in `$ARGUMENTS`, propose the latest one and confirm it with the user.
2. `make engine ENGINE=<engine> REF=<ref> [URL=<repository>]` — checks out the ref and commits the submodule, with its ref in README's Engines section and audio.cpp's `git describe` as `-DAUDIOCPP_VERSION` in `build.rs`. `URL` switches the submodule to a fork, or back to upstream, in the same commit.
3. Diff what ggen depends on between the old and new commits (old: `git rev-parse HEAD~1:<submodule>`):
   - `include/stable-diffusion.h`, `include/audiocpp.h` or `include/imaging.h`
   - for audio.cpp, `model_specs/*.json` that `src/ffi/sound.rs` includes, and the model list in `build.rs`
   - for sd.cpp, `src/api/templates/` that `src/ffi/image/h3.rs` includes
4. Adapt `src/ffi/` and `build.rs` to the changes.
5. `make build`, `make test`, `make lint`.
6. `make ab` over the cases of the families whose engine moved.
