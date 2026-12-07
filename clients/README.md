# Clients

A client runs jobs in a `ggen session` child process over stdio, with the binary it downloads or finds in `binaryDir`. Each language is one package under `clients/<language>`. The TypeScript client is the reference.

## Shared sources

| source               | gives                                                      |
| -------------------- | ---------------------------------------------------------- |
| `openapi.json`       | the request, output, session and error schemas             |
| `tests/conformance/` | the cases every client runs; its README gives their format |
| `examples/requests/` | a request for every kind                                   |

Each job request schema (`components.schemas.<Family><Operation>Request`) carries:

| key               | value                                                                    |
| ----------------- | ------------------------------------------------------------------------ |
| `x-outputs`       | the outputs under the default `formats`                                  |
| `x-frame-outputs` | for a `video.*` operation, the outputs with `formats.video` set to `png` |
| `x-media-inputs`  | the input keys that hold files                                           |

A client generates its kinds and their types from these, and never edits the generated files by hand.

## `open`

| option      | default                 | `ggen session`                                       |
| ----------- | ----------------------- | ---------------------------------------------------- |
| `modelDir`  | the binary's default    | `--model-dir`, once per directory                    |
| `binaryDir` | `<cache>/bin/<version>` |                                                      |
| `backend`   | `auto`                  | `--backend`                                          |
| `device`    | 0                       | `--device`                                           |
| `download`  | `true`                  | `--offline` when `false`                             |
| `engine`    | `native`                | `--engine`                                           |
| `hfToken`   |                         | the `HF_TOKEN` environment variable                  |
| `url`       |                         | `--url`; the binary is cpu's, metal's on macOS arm64 |
| `apiKey`    |                         | `--api-key-env GGEN_API_KEY` with that variable set  |

`<cache>` is `$GGEN_CACHE_DIR`, else `$XDG_CACHE_HOME/ggen`, else `~/.cache/ggen`. `<version>` is the server version the package pins. The options of a local session with `url`, and `apiKey` without it, are refused as `INPUT_INVALID`.

`close` closes the child's stdin and waits for it to exit; running jobs are cancelled and unsaved outputs removed.

## The binary

The release of `<version>` holds `manifest.json`, which maps `<platform>-<backend>` to an archive and `<platform>` to `ggen-probe` (`probes`). An archive extracts to `<binaryDir>/<platform>-<backend>/` with `bin/ggen` (`ggen.exe` on Windows) and `.archive-sha256`; `ggen-probe` goes to `<binaryDir>/<platform>-probe/<sha256>` (`<sha256>.exe` on Windows).

- An installed backend is checked against the `sha256` of `<binaryDir>/manifest.json`, or by `ggen --version` without it. A `<binaryDir>/manifest.json` of another version is refused.
- A missing archive comes from `<binaryDir>/manifest.json`, else from the release's manifest, which is saved as `<binaryDir>/manifest.json` when none is readable there. It is downloaded into a temporary directory under `binaryDir`, verified, extracted and renamed into place.
- `auto` is `metal` on macOS arm64. Elsewhere it is the first of `cuda`, `rocm`, `vulkan` and `cpu` with an installed binary or an archive in the manifest whose backend the devices report; the devices come from the first that runs of these backends' binaries, cpu's first, then the installed ones, then the rest, with `ggen-probe` before the first one to download. A failure of that backend is returned; another is not tried.

`tests/conformance/binaries.json` fixes the order of these steps and the errors.

## Jobs

- `generate(kind, {inputs, params, formats, components})` and `fetch(family, {components})` submit a job and return when it ends; several may run at once. A file input is a path, sent as `{"path": ...}`.
- Progress joins the `status` and `progress` events into one value: `status`, `queuePosition`, `stage`, `completed`, `total`. Each log record is reported as it is added.
- The result maps output names to outputs, with `request`, the request as run, which holds the filled-in `params.seed`. An output has `file`, a temporary file valid until `close`, its bytes, a stream, `save(path)`, and the metadata of its schema; `images` has `items`.
- Errors are one class, `GGenError`, with `code`: the server's `ErrorCode` with `field` and `log`, `BINARY_UNAVAILABLE` or `PROCESS_EXITED` with the child's last stderr. Cancellation follows the language's convention.

## Adding a client

- `clients/<language>/` with its generator, its tests and a README in the shape of the TypeScript one.
- Its runners for `tests/conformance/cases.json` and `binaries.json`, against `target/debug/ggen`.
- In `.github/workflows/ci.yml`, a `client <language> '<paths>'` line in `changes` and a job; `release-<language>.yml` for the tag `clients/<language>/v<version>`.
- A section under "Generate" in the top-level README.
