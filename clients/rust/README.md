# ggen-rs

Image, video, and audio generation for Rust. `GGen::open` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```sh
cargo add ggen-rs
cargo add tokio --features macros,rt-multi-thread
```

It runs on [Tokio](https://tokio.rs).

```rust
use ggen_rs::{GGen, Krea2ImageGenerate, Krea2ImageGenerateInputs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ggen = GGen::open().await?;

    let result = ggen
        .generate(Krea2ImageGenerate {
            inputs: Krea2ImageGenerateInputs {
                prompt: "A white ceramic teapot on a blue linen cloth in afternoon light.".into(),
                width: 1280,
                height: 720,
            },
            ..Default::default()
        })
        .await?;
    result.image.save("teapot.png").await?;

    ggen.close().await;
    Ok(())
}
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## Runpod

`runpod` starts the server on a [Runpod](https://github.com/shiwano/ggen/blob/main/docs/providers/runpod.md) Pod with your `RUNPOD_API_KEY`, relays the session to it, and stops it when the session closes.

```rust
use ggen_rs::{GGen, Runpod};

let ggen = GGen::builder()
    .runpod(Runpod::new(["NVIDIA A40", "NVIDIA L40S"]))
    .on_provision(|p| println!("{} {}", p.status, p.elapsed_ms))
    .open()
    .await?;
// ...
ggen.close().await;
```

`GGen::instances()` lists the Pods ggen started, and `GGen::stop_instances(names, force)` stops those not in use, or every one with `force`.

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
