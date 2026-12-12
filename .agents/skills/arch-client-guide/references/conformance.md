# Conformance cases

## Jobs

Each client runs `tests/conformance/cases.json` against `ggen session --engine fake` with an empty model dir, through its high-level API, with one `open` for all cases.

A case either generates (`kind`, `inputs`, and optionally `params`, `formats`) or fetches (`fetch` names the kind, and optionally `components` and `verify`). `{"$media": "<name>"}` in `inputs` is the absolute path of `tests/conformance/media/<name>`, passed the way the client takes a file path. `{"$nested": <n>}` is `<n>` arrays, each holding the next, the innermost empty. `"cancel": "onProgress"` cancels the job at its first progress notification with a `fraction`.

`expect` holds what must hold; each key is optional:

| key         | the call                                                                                                                                                                            |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `outputs`   | succeeds with exactly these outputs. Each has the listed metadata, and its file (each item's for `images`) has the output's `size` and `sha256`                                     |
| `request`   | returns a request containing these values                                                                                                                                           |
| `progress`  | notifies progress with these values at least once                                                                                                                                   |
| `error`     | fails with the client's error of this `code`, and this `field` and `message` when given. `"log": true` requires a non-empty log, each of whose records was notified as it was added |
| `cancelled` | fails the way the client reports a cancellation                                                                                                                                     |

`{"$type": "integer"}` matches any integer, `{"$type": "number"}` any number. An object matches when it contains the expected keys.

## Binaries

Each client runs `tests/conformance/binaries.json` against its own resolution of the `ggen` binary, with a fresh `binaryDir` per case and a local HTTP server as the release. The client takes the release's base URL in place of `https://github.com/shiwano/ggen/releases/download`, and reads `<base>/v<version>/manifest.json`.

The server serves:

| path                        | body                                                                                                                                          |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `/v<version>/manifest.json` | the manifest of the last `release` step; 404 before one                                                                                       |
| `/archives/<name>.zip`      | the zip of `archives.<name>`: each path maps to a binary's name, to `{"text": ...}`, or to `{"random": <n>}`, `<n>` random hexadecimal digits |
| `/binaries/<name>`          | the script of `binaries.<name>`                                                                                                               |
| `/status/<code>`            | an empty response with that status                                                                                                            |

A binary is a `/bin/sh` script, executable in its archive. With `"probe": true` it exits 2 when given arguments; with `exit` it exits with that code; with `--version` it prints `ggen <version>`, the client's server version unless `version` is given; otherwise it prints `{"devices": [...]}` with `{"backend": b, "index": 0, "name": b, "memoryTotal": 1}` for each `b` of `devices`.

A manifest is given as `{"version", "archives", "probe"}`. `version` defaults to the client's server version. `archives` maps a backend to an archive's name, to `{"archive", "sha256"}` to list it with another digest, or to `{"status"}` for an entry whose URL responds with that status. `probe` names the binary served as `ggen-probe`. Each entry's key, URL, `sha256` and `size` are filled in for the running platform.

`{platform}`, `{version}` and `{binaryDir}` in a case stand for the running platform, the client's server version and the case's `binaryDir`. A case is skipped on a platform that starts with one of `skip`. Steps run in order:

| step               | does                                                                                                                                                                        |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `release`          | serves this manifest, or responds with `{"status"}`                                                                                                                         |
| `save`             | writes this manifest as `<binaryDir>/<version>/manifest.json`                                                                                                               |
| `write`            | writes each text at its path under `binaryDir`, creating its directories                                                                                                    |
| `remove`           | removes this path under `binaryDir`                                                                                                                                         |
| `resolve`          | resolves the binary with `backend` (`auto` when absent), `download` and `pruneBinaries`                                                                                     |
| `listDevices`      | lists the devices with `download`                                                                                                                                           |
| `bundle`           | bundles `models` with `verify`, and with `backends` their binaries for `platform` into `binaryDir`, run by the binary under test with `--engine fake` and a fresh model dir |
| `defaultBinaryDir` | gives the default `binaryDir` with `env` set; `null` unsets one                                                                                                             |

`expect` holds what must hold after the step; each key is optional. Without `error`, the step succeeds.

| key          | the step                                                                                                                      |
| ------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `error`      | fails with the client's error of this `code`, whose message matches the regular expression `message`                          |
| `backend`    | resolves this backend                                                                                                         |
| `path`       | resolves this path, an executable for `resolve`                                                                               |
| `devices`    | lists, in order, `{"backend": b, "index": 0, "name": b, "memoryTotal": 1}` for each `b`                                       |
| `files`      | leaves these texts at these paths under `binaryDir`                                                                           |
| `downloaded` | reports download progress whose last `completed` and `total` are the size of this archive                                     |
| `throttled`  | reports download progress first with `completed` below `total`, each report but the last at least 250 ms after the one before |
| `requests`   | makes exactly these requests to the server, in this order                                                                     |
| `entries`    | leaves exactly these entries in each directory under `binaryDir`, `.` for itself; none when absent                            |
| `saved`      | leaves `<binaryDir>/<version>/manifest.json` equal to this manifest                                                           |
