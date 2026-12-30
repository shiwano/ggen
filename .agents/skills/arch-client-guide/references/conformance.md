# Conformance cases

## Jobs

Each client runs `tests/conformance/cases.json` against `ggen session --engine fake` with an empty model dir, through its high-level API, with one `open` for all cases.

A case either runs (`kind`, `inputs`, and optionally `formats`) or fetches (`fetch` names the kind, and optionally `components` and `verify`). `{"$media": "<name>"}` in `inputs` is the absolute path of `tests/conformance/media/<name>`, passed the way the client takes a file path. `{"$relative": "<name>"}` is the path `<name>` as given, passed the same way. With `"cwd": "<dir>"` the call runs with the process's current directory changed to `tests/conformance/<dir>` after `open`, and changed back after it. Java, whose process cannot change its current directory, skips such a case. `{"$nested": <n>}` is `<n>` arrays, each holding the next, the innermost empty. `"cancel": "onProgress"` cancels the job at its first progress notification with a `fraction`. A running case passes its `"id"` as the job ID. `{"$notUtf8": true}` is a string of the language that UTF-8 cannot represent, and `{"$notFinite": true}` a NaN or an infinity; a client whose strings or numbers cannot hold one skips such a case.

`expect` holds what must hold; each key is optional:

| key         | the call                                                                                                                                                                            |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `outputs`   | succeeds with exactly these outputs. Each has the listed metadata, and its file (each item's for `images`) has the output's `size` and `sha256`                                     |
| `contents`  | succeeds with an output of each of these names, whose contents, read through the client, contain these values                                                                       |
| `request`   | returns a request containing these values                                                                                                                                           |
| `progress`  | notifies progress with these values at least once                                                                                                                                   |
| `error`     | fails with the client's error of this `code`, and this `field` and `message` when given. `"log": true` requires a non-empty log, each of whose records was notified as it was added |
| `cancelled` | fails the way the client reports a cancellation                                                                                                                                     |

`{"$type": "integer"}` matches any integer, `{"$type": "number"}` any number, `{"$suffix": [...]}` an array ending with these items. An object matches when it contains the expected keys.

## Binaries

Each client runs `tests/conformance/binaries.json` against its own resolution of the `ggen` binary, with a fresh `binaryDir` per case and a local HTTP server as the release. Sessions left open at the end of a case are closed. The client takes the release's base URL in place of `https://github.com/shiwano/ggen/releases/download`, and reads `<base>/v<version>/manifest.json`.

The server serves:

| path                        | body                                                                                                                                          |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `/v<version>/manifest.json` | the manifest of the last `release` step; 404 before one                                                                                       |
| `/archives/<name>.zip`      | the zip of `archives.<name>`: each path maps to a binary's name, to `{"text": ...}`, or to `{"random": <n>}`, `<n>` random hexadecimal digits |
| `/binaries/<name>`          | the script of `binaries.<name>`                                                                                                               |
| `/status/<code>`            | an empty response with that status                                                                                                            |
| `/stalled/<name>.zip`       | the headers and the first half of `/archives/<name>.zip`, then nothing until the client disconnects                                           |

A binary is a `/bin/sh` script, executable in its archive. With `"probe": true` it exits 2 when given arguments; with `exit` it exits with that code; with `--version` it prints `ggen <version>`, the client's server version unless `version` is given; with `session` it exits 2 unless its first argument is `session`, prints each line of `start`, then, for each array of `reply`, reads one line and prints each line of that array, and exits; with `print` it prints that text; otherwise it prints `{"devices": [...]}` with `{"backend": b, "index": 0, "name": b, "memoryTotal": 1}` for each `b` of `devices`.

A manifest is given as `{"version", "archives", "probe"}`. `version` defaults to the client's server version. `archives` maps a backend to an archive's name, to `{"archive", "sha256"}` to list it with another digest, to `{"status"}` for an entry whose URL responds with that status, or to `{"stalled"}`, the name of an archive, for an entry whose URL is `/stalled/<name>.zip`. `probe` names the binary served as `ggen-probe`. Each entry's key, URL, `sha256` and `size` are filled in for the running platform.

`{platform}`, `{version}` and `{binaryDir}` in a case stand for the running platform, the client's server version and the case's `binaryDir`. A case is skipped on a platform that starts with one of `skip`. Steps run in order:

| step               | does                                                                                                                                                                                                                                                                                          |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `release`          | serves this manifest, or responds with `{"status"}`                                                                                                                                                                                                                                           |
| `save`             | writes this manifest as `<binaryDir>/<version>/manifest.json`                                                                                                                                                                                                                                 |
| `write`            | writes each text at its path under `binaryDir`, creating its directories                                                                                                                                                                                                                      |
| `remove`           | removes this path under `binaryDir`                                                                                                                                                                                                                                                           |
| `age`              | sets the last modification of each path under `binaryDir` this many seconds back, after `write`                                                                                                                                                                                               |
| `resolve`          | resolves the binary with `backend` (`auto` when absent), `download`, `pruneBinaries` and, as an internal option, `idleTimeout` in milliseconds; with `"throw": true`, the download progress callback throws an error of the client's error class at its first call, or panics where it cannot |
| `listDevices`      | lists the devices with `download`, and `throw` as for `resolve`                                                                                                                                                                                                                               |
| `bundle`           | bundles `models` with `verify`, and with `backends` their binaries for `platform` into `binaryDir`, run by the binary under test with `--engine fake` and a fresh model dir                                                                                                                   |
| `defaultBinaryDir` | gives the default `binaryDir` with `env` set; `null` unsets one                                                                                                                                                                                                                               |
| `open`             | opens a local session with `backend`                                                                                                                                                                                                                                                          |
| `instances`        | lists the instances with the binaries of `binaryDir`                                                                                                                                                                                                                                          |
| `run`              | runs `kind` with `inputs` and the job ID `id` on the session opened last                                                                                                                                                                                                                      |

`expect` holds what must hold after the step; each key is optional. Without `error`, the step succeeds.

| key          | the step                                                                                                                      |
| ------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `error`      | fails with the client's error of this `code`, whose message matches the regular expression `message`                          |
| `thrown`     | fails with what the download progress callback threw, as it is                                                                |
| `backend`    | resolves this backend                                                                                                         |
| `path`       | resolves this path, an executable for `resolve`                                                                               |
| `devices`    | lists, in order, `{"backend": b, "index": 0, "name": b, "memoryTotal": 1}` for each `b`                                       |
| `files`      | leaves these texts at these paths under `binaryDir`                                                                           |
| `downloaded` | reports download progress whose last `completed` and `total` are the size of this archive                                     |
| `throttled`  | reports download progress first with `completed` below `total`, each report but the last at least 250 ms after the one before |
| `requests`   | makes exactly these requests to the server, in this order                                                                     |
| `entries`    | leaves exactly these entries in each directory under `binaryDir`, `.` for itself; none when absent                            |
| `saved`      | leaves `<binaryDir>/<version>/manifest.json` equal to this manifest                                                           |

## Sessions

Each client runs `tests/conformance/sessions.json` against `target/debug/ggen` with `--engine fake` and the `cpu` backend, through its high-level API, with a fresh directory per case. Sessions and servers left open at the end of a case are closed, the sessions first. A case may run beside others. PHP, whose client runs one job at a time, skips a case with a `run` between `start` and `cancel`.

`{dir}` in a case stands for the case's directory and `{url}` for the `url` of the server started last. `{"$repeat": <n>}` in `inputs` is the string of `<n>` `a`s. A step holds one of these; steps run in order:

| step          | does                                                                                                                                                                                 |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `write`       | writes each text at its path under `{dir}`, creating its directories                                                                                                                 |
| `serve`       | starts a server with `modelDir` (`{dir}/models` when absent), `host` and `apiKey`                                                                                                    |
| `open`        | opens a session with `url`, `modelDir`, `device`, `outputTtl` and `apiKey`; without `url`, also with the fake engine, the `cpu` backend and `{dir}/models` when `modelDir` is absent |
| `run`         | runs `kind` with `inputs`, `components` and the job ID `id` on the session opened last                                                                                               |
| `start`       | starts what `run` would, and goes on at its first progress with a `fraction`                                                                                                         |
| `cancel`      | cancels the job started last, the way the client cancels, and waits until its call ends                                                                                              |
| `kill`        | kills the process of the `session` opened last or of the `server` started last, and waits until it is gone                                                                           |
| `close`       | closes the session opened last                                                                                                                                                       |
| `closeServer` | closes the server started last                                                                                                                                                       |
| `waitServer`  | waits for the server started last to exit                                                                                                                                            |

`expect` holds what must hold after the step; each key is optional. Without `error` or `cancelled`, the step succeeds.

| key         | the step                                                                                                                        |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `error`     | fails with the client's error of this `code`, and this `field` when given, whose stderr matches the regular expression `stderr` |
| `cancelled` | fails with the code `CANCELLED`, or the way the client reports a cancellation                                                   |
| `url`       | gives a server whose `url` matches this regular expression                                                                      |
| `outputs`   | succeeds with these outputs, as for a job                                                                                       |
| `expires`   | gives outputs whose files are gone within 30 seconds                                                                            |

## Runpod

Each client runs `tests/conformance/runpod.json` with a fresh `target/debug/ggen-fake-provider runpod --ggen <target/debug/ggen> --api-key conformance-key --lease-ttl 1` per case. The fake prints one line of JSON; the client runs `ggen` with each of its `env` set and `RUNPOD_API_KEY` set to `conformance-key`, and calls its control API at `control`. Closing the fake's stdin ends it with its Pods. `fake-providers/src/lib.rs` lists the control API, `fake-providers/src/runpod.rs` the switches of `PATCH state`.

Steps run in order, through the client's high-level API with a `binaryDir` linking to the binary under test. Sessions left open at the end of a case are closed.

| step        | does                                                                                                                                                                                         |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `fake`      | sends this object to the control API's `PATCH state`                                                                                                                                         |
| `open`      | opens a session on Runpod with these options: `gpu`, `name`, `containerDisk`, `unusedTimeout`, `apiKey`, the tokens `hfToken` and `civitaiToken`, and `ggenApiKey` as the session's `apiKey` |
| `connect`   | opens a session with the `url` of the listed instance named `name`, and `ggenApiKey` as its `apiKey`                                                                                         |
| `run`       | runs `kind` with `inputs` on the session opened last                                                                                                                                         |
| `close`     | closes the session opened last                                                                                                                                                               |
| `instances` | lists the instances, with `apiKey`                                                                                                                                                           |
| `stop`      | stops the instances of `names`, every one when absent, with `force` and `apiKey`                                                                                                             |

`expect` holds what must hold after the step; each key is optional. Without `error`, the step succeeds. An expected array matches an array of its length whose items match in order.

| key         | the step                                                                                             |
| ----------- | ---------------------------------------------------------------------------------------------------- |
| `error`     | fails with the client's error of this `code`, whose message matches the regular expression `message` |
| `provision` | reports the session's provision with these statuses, in order, a repeated status once                |
| `outputs`   | succeeds with these outputs                                                                          |
| `instances` | lists these instances                                                                                |
| `stopped`   | gives these instances as stopped                                                                     |
| `created`   | leaves these bodies in the control API's `GET created`, every creation request so far                |
| `pods`      | leaves these Pods in the control API's `GET instances`                                               |
