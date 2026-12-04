# Contributing

## Build and start

From the repository root on x86_64 Linux, load the Nix dev shell with direnv, build the CPU server and start it:

```sh
git submodule update --init --recursive
cp .envrc.example .envrc
direnv allow
make build
mkdir -p models
./target/release/ggen serve --backend cpu --model-dir ./models --port 8080
```

For a Linux GPU build, select its dev shell in `.envrc` (`use flake .#cuda`, `.#rocm` or `.#vulkan`), run `make build`, and pass the same backend to the server. On macOS arm64, `make build` defaults to `metal`. On Windows x64, build libvpx as in the [release workflow](.github/workflows/release.yml), set `GGEN_LIBVPX_DIR` to the directory containing `vpxmd.lib`, and `make build` writes `target/release/ggen.exe`. The server binds to `127.0.0.1` by default. Omitting `--port` selects an available port and prints it in the first JSON line on stdout.

## Development

Run `make format` to format the code, `make format CHECK=1` to check formatting, and `make lint` to run Clippy.

Run `make test` for the model-independent tests. To build a ZIP and SHA-256 checksum in `dist/`, run `make package BACKEND=cpu` in a shell with Python 3.11 or later and the native build tools for the selected backend. Linux packaging also requires `patchelf` on `PATH`. See the [release workflow](.github/workflows/release.yml) for platform dependencies.

`make clean` removes `target/`, `dist/`, the A/B results, and Python caches. `make gc` runs `nix store gc`, which deletes every Nix store path that no GC root references, including those from other projects.

If CUDA packaging cannot find the Toolkit EULA, set `CUDA_LICENSE` to the EULA text file for the bundled Toolkit version.

See [AGENTS.md](AGENTS.md) for the design policy, commit rules, and real-model verification.
