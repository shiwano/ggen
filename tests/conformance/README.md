# Conformance cases

Each client runs `cases.json` against `ggen session --engine fake` with an empty model dir, through its high-level API, with one `open` for all cases.

A case either generates (`kind`, `inputs`, and optionally `params`, `formats`) or fetches (`fetch` names the family). `{"$media": "<name>"}` in `inputs` is the absolute path of `media/<name>`, passed the way the client takes a file path. `"cancel": "onProgress"` cancels the job at its first progress notification.

`expect` holds what must hold; each key is optional:

| key         | the call                                                                                                                                                                            |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `outputs`   | succeeds with exactly these outputs. Each has the listed metadata, and its file (each item's for `images`) has the output's `size` and `sha256`                                     |
| `request`   | returns a request containing these values                                                                                                                                           |
| `progress`  | notifies progress with these values at least once                                                                                                                                   |
| `error`     | fails with the client's error of this `code`, and this `field` and `message` when given. `"log": true` requires a non-empty log, each of whose records was notified as it was added |
| `cancelled` | fails the way the client reports a cancellation                                                                                                                                     |

`{"$type": "integer"}` matches any integer. An object matches when it contains the expected keys.
