---
name: arch-client-guide
description: How the client packages under `clients/<language>` work and what every one implements — generated kinds, binary resolution, the session, jobs, errors — and the conformance cases they share in `tests/conformance/`. Use when changing a client, adding a client for another language, or adding or changing a conformance case.
---

A client runs jobs in a `ggen session` child process over stdio, with the binary it downloads or finds in `<binaryDir>/<version>`. Each language is one package under `clients/<language>`; `clients/typescript` is the reference.

## Shared sources

| source                                                                          | gives                                                                               |
| ------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `openapi.json`                                                                  | the request, output, session and error schemas                                      |
| `tests/conformance/cases.json`, `sessions.json`, `binaries.json`, `runpod.json` | the cases every client runs, in [the conformance format](references/conformance.md) |
| `docs/samples/`                                                                 | a request for every kind                                                            |

A behavior every client shares is a conformance case; a client's own tests cover only what is particular to its language. A change to a shared behavior changes the case and every client's implementation together. `scripts/__tests__/test_conformance.py` fails when a client's runners never read a key of a case, of a step or of its `expect`.

## Generated kinds

A client generates its types from `openapi.json` and its kinds from these keys of each job request schema (`components.schemas.<Family><Variant><Operation>Request`). Generated files are never edited by hand.

| key                | value                                                                                                                                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `x-outputs`        | the outputs under the default `formats`                                                                                                                                                    |
| `x-format-outputs` | for a `video.*` operation, the outputs under each other `formats`: `VideoFrames` with `frames`, `Frames` with `images`, `Frame` with `image`, `Audio` with `audio`, `Raster` with `raster` |
| `x-media-inputs`   | the input keys that hold files                                                                                                                                                             |

A client also generates its output types. The discriminator of `SessionOutput` maps each output `type` to its schema `Session<Name>Output`:

- with `file` and the media type `application/json`, a file whose contents are the schema `<Name>`, read through the client's one generic read; the schemas `<Name>` refers to are types too
- with `file` and another media type, a file with the schema's other properties as metadata
- with `items`, `images`

## `open`

| option          | default              | `ggen session`                                       |
| --------------- | -------------------- | ---------------------------------------------------- |
| `modelDir`      | the binary's default | `--model-dir`, once per directory                    |
| `binaryDir`     | `<bin>`              |                                                      |
| `pruneBinaries` | `true`               |                                                      |
| `backend`       | `auto`               | `--backend`                                          |
| `device`        | 0                    | `--device`                                           |
| `download`      | `true`               | `--offline` when `false`                             |
| `engine`        | `native`             | `--engine`                                           |
| `hfToken`       |                      | the `HF_TOKEN` environment variable                  |
| `civitaiToken`  |                      | the `CIVITAI_TOKEN` environment variable             |
| `url`           |                      | `--url`; the binary is cpu's, metal's on macOS arm64 |
| `apiKey`        |                      | the `GGEN_API_KEY` environment variable              |
| `outputTtl`     | the binary's, 3600   | `--output-ttl`                                       |

`<bin>` is `$GGEN_BINARY_DIR`, else `$XDG_CACHE_HOME/ggen/bin`, else `~/.cache/ggen/bin`. `<version>` is the server version the package pins (`SERVER_VERSION` in TypeScript's `src/version.ts`). The options of a local session with `url`, and `apiKey` without `url` or `runpod`, are refused as `INPUT_INVALID`, as is an empty `apiKey`, also by `serve`. The child of `open` or `serve` has `GGEN_API_KEY` only from `apiKey`, never from the caller's environment.

`close` closes the child's stdin and waits for it to exit; running jobs are cancelled and unsaved outputs removed.

## `serve`

`serve`, static, runs `ggen serve --exit-on-stdin-eof` with the options of a local `open` but `outputTtl` and the binary they resolve, plus:

| option   | default     | `ggen serve`                            |
| -------- | ----------- | --------------------------------------- |
| `host`   | `127.0.0.1` | `--host`                                |
| `port`   | 0           | `--port`                                |
| `apiKey` |             | the `GGEN_API_KEY` environment variable |

It returns once the child prints `{"event": "listening", "host", "port"}`, with `backend`, `host`, `port`, and `url`, whose host is `127.0.0.1` for `0.0.0.0` and `[::1]` for `::`. An exit before that is `PROCESS_EXITED` with the child's last stderr. `url` is refused as `INPUT_INVALID`. The child keeps the caller's process alive. `exited` settles when it exits: fulfilled after `close` or exit status 0, else `PROCESS_EXITED`. `close` closes the child's stdin and waits for it to exit.

## The binary

The release of `<version>` holds `manifest.json`, which maps `<platform>-<backend>` to an archive and `<platform>` to `ggen-probe` (`probes`). The release's base URL is an internal option, defaulting to `https://github.com/shiwano/ggen/releases/download`. Below, `<dir>` is `<binaryDir>/<version>`. An archive extracts to `<dir>/<platform>-<backend>/` with `bin/ggen` (`ggen.exe` on Windows) and `.archive-sha256`; `ggen-probe` goes to `<dir>/<platform>-probe/<sha256>` (`<sha256>.exe` on Windows).

- An installed backend is checked against the `sha256` of `<dir>/manifest.json`, or by `ggen --version` without it. A `<dir>/manifest.json` of another version is refused.
- A missing archive comes from `<dir>/manifest.json`, else from the release's manifest, which is saved as `<dir>/manifest.json` when none is readable there. It is downloaded into a temporary directory under `<dir>`, verified, extracted and renamed into place; a download that receives nothing for 60 seconds fails, and so does an archive with an entry whose name holds `\`, `:` or a `..` part or is absolute. Then, with `pruneBinaries`, each other directory in `binaryDir` named `<major>.<minor>.<patch>`, optionally followed by `-` or `+` and ASCII letters, digits, `.`, `-` and `+`, is removed; a failure to remove one is ignored.
- A resolution with `download` first removes the temporary directories in `<dir>`, those whose name starts with `.<platform>-`, where neither the directory nor its `archive.zip` was modified for an hour. A failure to remove one is ignored.
- Download progress is reported at the first chunk, then at most once per 250 ms, and at the end of the download. What the progress callback throws reaches the caller as it is, and no other backend is tried.
- `auto` is `metal` on macOS arm64. Elsewhere it is the first of `cuda`, `rocm`, `vulkan` and `cpu` with an installed binary or an archive in the manifest whose backend the devices report; the devices come from the first that runs of these backends' binaries, cpu's first, then the installed ones, then the rest; when the manifest has `ggen-probe` for the platform, from the installed ones, then `ggen-probe` in place of the rest. A failure of that backend is returned; another is not tried.

`tests/conformance/binaries.json` fixes the order of these steps and the errors.

## Jobs

- `run(kind, {inputs, formats, components})` and `fetch(kind, {components, verify})` submit a job and return when it ends; several may run at once. The job ID, when absent or empty, is a random UUID. `fetch` sends `{"kind": "fetch", "model": {"kind", "components"}}`, with `"verify": true` when `verify` is set. A file input is a path, sent as `{"path": ...}`; a relative path is made absolute against the caller's current directory at the call, an empty one is sent as it is.
- `bundle({models, platform, backends, binaryDir, modelDir, hfToken, civitaiToken, verify})`, static, runs `ggen bundle --binary-dir --platform --backend --manifest <base>/v<version>/manifest.json` when `binaryDir` is given, then fetches each of `models`, a kind or `{kind, components}`, with `verify` in a session; both with the CPU binary, Metal's on macOS arm64. `binaryDir` and `backends` without the other are refused as `INPUT_INVALID`; a failed `ggen bundle` is `BINARY_UNAVAILABLE` with its last stderr line, without `Error: `, as the message, or with the exit status when stderr is empty. Progress names the kind.
- Progress is each `status` event: `status`, `queuePosition`, `fraction`. Each log record is reported as it is added.
- The result maps output names to outputs, with `request`, the request as run, which holds the filled-in `inputs.seed`. An output has `file`, a temporary file valid until `outputTtl` seconds after its job ends or `close`, its bytes, a stream, `save(path)`, and the metadata of its schema; `images` has `items`.
- Errors are one class, `GGenError`, with `code`: the server's `ErrorCode` with `field` and `log`, `BINARY_UNAVAILABLE` or `PROCESS_EXITED` with the child's last stderr. A `failed` or `error` event without `error` fails its job or query with `INTERNAL`. So does an event that cannot be read, at least a `status` event whose `status` is not a string and a `succeeded` event whose `outputs` is not an array; when it does not end the job, the client also cancels the job. A line that is not a JSON object, and an event of an unknown type, are ignored. Cancellation follows the language's convention.

## Engine plugins

`clients/unity` and `clients/unreal` package another client for a game engine. Neither has a conformance runner.

### Unity

- The C# client as a Unity package.
- `Scripts~/plugins.py` builds `Plugins/`, which git ignores and the npm package holds.
- `Tests~/` compiles `Runtime/`, `Editor/` and the tests of `Tests~/Host` against stubs of the Unity and NUnit APIs they use; CI runs only this.
- With an installed editor, after `Scripts~/plugins.py`, `Unity -batchmode -projectPath Tests~/Host -runTests -testPlatform EditMode` runs the tests of `Tests~/Host` against the fake engine; it exits with 0 when they pass.

### Unreal

- The C++ client as an Unreal Engine plugin.
- `Scripts/vendor.py` copies the C++ client into `Source/ThirdParty/ggen`, which git ignores and the release zip holds.
- `Tests/` compiles `Source/GGen` and the automation tests of `Tests/Host` against stubs of the Unreal Engine API they use, and links `Source/GGen`, which fails when a source of the C++ client has no wrapper in `Private/Client`; CI runs only this.
- With an installed engine, `Scripts/build.py --engine <dir> --out <dir>` builds and links the plugin, and `Scripts/test.py` with the same arguments runs the automation tests of `Tests/Host` in the editor against the fake engine.

## Adding a client

- `clients/<language>/` with a package manifest pinning the server version, and generate, typecheck, lint, format and test commands.
- Runners for the conformance suites against `target/debug/ggen` and `target/debug/ggen-fake-provider` (`cargo build` first). What `clients/typescript/test/ggen.test.ts` checks beyond them has a counterpart in the language's own tests.
- `.github/workflows/client-<language>.yml`, which regenerates, checks the generated files are unchanged and lints on the oldest runtime version its upstream supports, the package's lower bound, and tests on that one and the latest; with `released`, against the released server. `ci.yml` calls it, with a `client <language> '<paths>'` line in `changes`, and so does `release-<language>.yml`, publishing on the tag `clients/<language>/v<version>` like `release-typescript.yml`; PHP has neither, only a job in `ci.yml`, as Packagist takes the server tag `v<version>`. Run `gh actions-lock` after changing the actions a workflow uses.
- A README in the shape of `clients/typescript/README.md`, and the language's section under "Run" in the top-level README.
