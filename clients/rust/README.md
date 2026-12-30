# ggen-rs

Run image, video, and audio models from Rust. `GGen::open` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a job downloads the weights it needs.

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
        .run(Krea2ImageGenerate {
            inputs: Krea2ImageGenerateInputs {
                prompt: "A white ceramic teapot on a blue linen cloth in afternoon light.".into(),
                width: 1280,
                height: 720,
                ..Default::default()
            },
            ..Default::default()
        })
        .await?;
    result.image.save("teapot.png").await?;

    ggen.close().await;
    Ok(())
}
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Linux arm64 (CUDA, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

A [provider](https://github.com/shiwano/ggen#rented-gpus)'s option starts the server on a rented GPU, relays the session to it, and stops it when the session closes.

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

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
