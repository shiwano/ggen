---
name: arch-operation-guide
description: What an operation is made of and what adding or changing one touches — the schema in `src/operations/`, its homepage and default weights' licenses, validation, the engine mapping in `src/ffi/`, and the files generated from the registry. Use when adding a family or an operation, changing an operation's schema or default weights, or deciding the license of a default weight.
---

An operation is one `src/operations/<name>.json` in `SOURCES` of `src/operations/registry.rs`. `<name>` is the family, with a suffix such as `_edit`, `_generate` or the variant for its other operations. The list's order is the order of `GET /v1/operations`, `openapi.json` and the operations on a family's page.

## Schema

`src/operations/definition.rs` and `src/operations/input.rs` hold the types of these keys; an unknown key fails to load.

| key                              | holds                                                                                                                |
| -------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| `family`, `variant`, `operation` | the kind `<family>[:<variant>]/<operation>`                                                                          |
| `homepage`                       | the page of the model the default weights come from                                                                  |
| `description`                    | what the operation does, and what tells it from the others of its `operation`                                        |
| `components.<key>`               | `default` (`file`, `url`, `sha256`, `loras`), `license` (`name`, `url`), `loras`, `packageFile`, `required`          |
| `inputs`                         | `type`, `required`, `default`, `min`, `max`, `multipleOf`, `minItems`, `maxItems`, `enum`, `nonBlank`, `description` |
| `outputs`                        | what the engine produces, by name and type; `format_choices` derives the `formats` from them                         |

- A default's `file` is its `url` without `https://` and `/resolve/main/`. Every default has `url` and `sha256`, and so does each of its `loras`, which a component with `loras` may have.
- For imaging.cpp, use the GGUF precision recommended for that checkpoint in `engines/imaging.cpp/docs/models/<name>.md`. Check the download link and CLI example for the selected checkpoint.
- `components` may instead be the kind of another operation, whose components it then has.
- An input with `shared` has the keys of that entry of `src/operations/shared.json` under its own.
- A component key in several operations of a variant has the same default in each.
- A field without `default` is required unless `required: false`. `inputs.seed` has `required: false`, no default and `min` 0; `max` is 9007199254740991, or 4294967295 where the engine takes a 32-bit seed. Any other input with `required: false` and no default says in its `description`, in a sentence starting `Omitted`, what omitting it does. `src/ffi/` never supplies a default.
- A `reference[]` has `text: false` where the model does not use what the voice says; its items then take no `text`.
- A `point[]` has `foreground: false` where every point is one of the subject; its items then take no `foreground`.
- A field's `description` says only what the name and constraints do not.
- The operation's `description` is one to three English sentences, checked against the model's page and ggen's inputs and outputs. It makes no claim of quality or rank.
- A field reuses an existing name where it means the same: `prompt`, `negativePrompt`, `width`, `height`, `images`, `audios`, `references`, `seed`, `steps`, `cfgScale`, `sampler`, `scheduler`, `length`, `fps`, `duration`, `maxTokens`. `src/ffi/` reads these names; a new one needs mapping there.

## Families, variants and operations

- The family is the engine's name for the model (sd.cpp's and imaging.cpp's `docs/models/<name>.md`, audio.cpp's `model_specs/<name>.json`), with its version number, without a `v`, joined to the word before it and `.` as `_`: `qwen_image_2.1` is `qwen_image2_1`, `xtts_v2` is `xtts2`.
- The default variant has no `variant`: the one the engine uses for its basic mode. Another is named after its upstream checkpoint, lowercased, when that name tells its task (`ref2va`, `voicedesign`), else after the task (`deblur`, not `gopro`).
- Where the default weights are distilled, the undistilled ones are the variant `base`, or `<variant>_base` for another variant.
- A variant is another upstream checkpoint of the family, trained for another task or data, or not distilled. Another size or quantization is not a variant: callers pass it in `components`.
- The operation is what the model does, not the engine's name for the task. A model that does what an existing operation does takes its name, also where its target, inputs or output types differ: `yunet/image.detect` returns `faces`, `rf_detr/image.detect` `detections`. The family and the `description` tell them apart.
- `fetch` downloads the defaults of the kinds it is given.
- The request reaching `src/ffi/` carries `family` and, for a variant, `variant`.

## Homepage and licenses

`curl https://huggingface.co/api/models/<repo>` gives `cardData.license`, `license_name`, `license_link`, `base_model` and the repository's files (`siblings`).

- The model is the upstream release the file comes from: a repackaged repository (Comfy-Org, GGUF conversions, audio-cpp) leads to it through `base_model`.
- Every component has the license of the release that ships it, its text encoder and VAE included. A file from another release (a stock Qwen3 GGUF, an ASR model) has that release's license.
- `name`: the SPDX identifier for an SPDX license, else the title of the license document.
- `url`: the release's license file, else its `license_link`, else `https://spdx.org/licenses/<id>.html`.
- When the license file and the card metadata disagree, the file wins.
- Ask the user to review new licenses before committing.

## Validation

`validate` checks the schema's constraints. A rule across fields or particular to a family is a function in the family's entry of `FAMILIES` in `src/operations/rules.rs`: `inputs` checks the request, with a test in `tests/operations/`; `upscaled`, `image`, `video` and `written` check the size of its media, with a test in `src/operations/rules/tests.rs`. A component only some requests need, like `asr` for an untranscribed reference, is the entry's `prepares`, and `unused_component` drops it.

## Engine

A session's configuration is the family, the component files with their LoRAs, and the upscale factor: operations of a family loading the same files share one session, except in audio.cpp, whose session runs one task. `load` in `src/ffi/load.rs` picks the engine from the family; what differs between operations is handled when running.

- sd.cpp: `diffusionModel`, `llm` and `vae`, with `uncondDiffusionModel`, `tokenizer`, `embeddingsConnectors` and `audioVae` optional; LoRAs on `diffusionModel` and `llm`. Generation reads `prompt`, `width`, `height`, `seed`, `steps`, `cfgScale`, `sampler` and `scheduler` (`src/ffi/image.rs`); seedvr2, the upscalers and MiniMax-H3 have their own paths under `src/ffi/image/`.
- audio.cpp: a family whose `model` has `packageFile`. Each component with `packageFile` is linked under that name into a temporary package, opened at `model`'s file, or at the package for `yue2` and `minimax_music3`. `build.rs` builds the engine for these families and embeds the model spec of each. A family's `task` is in `open` of `src/ffi/sound.rs`; options map to `audiocpp_request_set_option` keys in `run`. On a GPU whose total memory is less than `smallGpu.belowGib` of `model`, its `sessionOptions` go to the session; run `measure.py` for the family again after changing them.
- imaging.cpp: a family in `ARCHITECTURES` of `src/operations/imaging.rs`, its GGUF in `model`, and in `flowModel` the optical flow model that video inpainting also needs. `request_task` in `src/ffi/imaging.rs` gives imaging.cpp's task for the family and operation; the file also maps the inputs to `imaging_request_set_int` keys and each result to an output by its format: images and masks to `image`, float maps to `raster` (`poses` to `poses`), the camera matrix to `intrinsics`, vectors to `embedding`, detections to `detections`, faces to `faces`, texts to `caption`, class probabilities to `classes`, point tracks to `trajectories`, the matrices of every frame to `cameras`. `video.interpolate` runs once per pair of frames.
- Progress: the engine's events with a `total` are work counters, and each new stage or sample pass starts a segment of the job's `fraction` (`src/server/progress.rs`). A program that repeats heavy work in a DGL `map` or `fold` counts the repetitions itself as one counter, as relay_vsr and seedvr2 count frames and kandinsky_imagesr tiles, or its fraction nears 1 after a few repetitions.

## Files with an operation

- `tests/models/cases/<family>/<case>.json`, a variant's cases named `<variant>-<case>`; an `upload` names a file of `tests/models/media/` by its sha256.
- `docs/samples/<family>[.<variant>]-<operation, . as ->/request.json`, without `components`, a request that shows what the operation is for; an `upload` names a file of `docs/samples/media/` by its sha256. `measure.py --samples` adds the preview of a new video to `docs/samples/previews/`; delete the preview of a replaced one first.
- `docs/operations.json` holds what `docs/operations/` shows and the API and the clients do not have: `measurement` and `sample` of every kind. `python3 tests/models/measure.py --samples <kind>` writes both and the sample's files, on any GPU backend with an otherwise idle GPU and `ffmpeg`; without `--samples` it writes only `measurement`. On CUDA on Linux it also limits the GPU to 24 and 16 GiB where the job may not fit. Never write either by hand. `tests/docs.rs` requires both again after a change to `request.json` or to a default weight; an engine update does not.
- `make openapi` regenerates `openapi.json`, `docs/operations/` and the clients' kinds.
- The README's Operations table links the family to `docs/operations/<family>.md`.
- `make ab CASES=<family>` gives the PR's report.
