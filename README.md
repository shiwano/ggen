# ggen

[![CPU](https://img.shields.io/badge/CPU-555555)](#hardware) [![CUDA](https://img.shields.io/badge/CUDA-76B900?logo=nvidia&logoColor=white)](#hardware) [![ROCm](https://img.shields.io/badge/ROCm-ED1C24?logo=amd&logoColor=white)](#hardware) [![Vulkan](https://img.shields.io/badge/Vulkan-AC162C?logo=vulkan&logoColor=white)](#hardware) [![Metal](https://img.shields.io/badge/Metal-000000?logo=apple&logoColor=white)](#hardware)

Run image, video, and audio models as a library from many languages. No Python required.

https://github.com/user-attachments/assets/5bd85391-f366-4c9f-8456-252ce66260ad

```ts
import { GGen } from "@shiwano/ggen";

await using ggen = await GGen.open();

const { image } = await ggen.run("krea2/image.generate", {
  inputs: {
    prompt: "A white ceramic teapot.",
    width: 1280,
    height: 720,
  },
});
await image.save("teapot.png");
```

`GGen.open()` downloads the ggen binary for your platform on first use and starts it, and a job downloads the weights it needs. ggen runs for as long as the object lives and keeps the last model loaded; a request for another model unloads it first.

- **Nothing to set up.** No Python environment, and no second app to keep running.
- **No platform lock-in.** No API to sign up for, no per-call billing, no vendor app, agent, skill, or MCP server.
- **No workflow graphs.** One request runs one model. Chaining, prompts, and editing belong to your app.
- **Nothing drifts.** The same library version gives the same results on the same machine.

## Install

| Platform                                   | Install                                                               | Requires                     |
| ------------------------------------------ | --------------------------------------------------------------------- | ---------------------------- |
| [TypeScript](clients/typescript/README.md) | `npm install @shiwano/ggen`                                           | Node.js 22+                  |
| [Python](clients/python/README.md)         | `pip install ggen-py`                                                 | Python 3.11+                 |
| [Ruby](clients/ruby/README.md)             | `gem install ggen`                                                    | Ruby 3.3+                    |
| [PHP](clients/php/README.md)               | `composer require shiwano/ggen`                                       | PHP 8.3+                     |
| [Go](clients/go/README.md)                 | `go get github.com/shiwano/ggen/clients/go`                           | Go 1.27+                     |
| [Rust](clients/rust/README.md)             | `cargo add ggen-rs`                                                   | Rust 1.89+                   |
| [C#](clients/csharp/README.md)             | `dotnet add package GGen`                                             | .NET 8+ or .NET Standard 2.1 |
| [C++](clients/cpp/README.md)               | CMake `FetchContent`                                                  | C++20, CMake 3.21+           |
| [Java](clients/java/README.md)             | `io.github.shiwano:ggen` from Maven Central                           | Java 21+                     |
| [Unity](clients/unity/README.md)           | `io.github.shiwano.ggen.unity` from npm                               | Unity 6000.0+                |
| [Unreal](clients/unreal/README.md)         | `GGen` plugin from the releases                                       | Unreal Engine 5.6+           |
| [Docker](#docker)                          | `docker pull ghcr.io/shiwano/ggen:<version>-cuda`                     | x86_64, arm64                |
| [Shell](#shell)                            | [Download a release](https://github.com/shiwano/ggen/releases/latest) | —                            |

## Hardware

| Backend | GPU                                                         | Driver                                                                                            |
| ------- | ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| CUDA    | NVIDIA, compute capability 7.5 or later                     | Supports CUDA 12                                                                                  |
| ROCm    | AMD `gfx1100`, `gfx1101`, `gfx1151`, `gfx1200` or `gfx1201` | Linux: `amdgpu` with access to `/dev/kfd`.<br>Windows: one that provides `amdhip64_7.dll` (HIP 7) |
| Vulkan  | Vulkan 1.2 with 16-bit storage buffers                      | —                                                                                                 |
| Metal   | Apple silicon                                               | —                                                                                                 |
| CPU     | —                                                           | —                                                                                                 |

ggen runs on Linux x86_64 and Windows x64 (CUDA, ROCm, Vulkan, CPU), Linux arm64 (CUDA, CPU) and macOS arm64 (Metal). It picks the first of CUDA, ROCm, Vulkan and CPU that the machine can run; the `backend` and `device` options can choose another.

### Rented GPUs

| Provider                           | Requires                                                          | Billing                                     |
| ---------------------------------- | ----------------------------------------------------------------- | ------------------------------------------- |
| [Runpod](docs/providers/runpod.md) | [API key](https://console.runpod.io/user/credentials?tab=api-key) | [Per second](https://www.runpod.io/pricing) |

Without a GPU, ggen can run on one rented from a cloud provider. The GPU is rented when a session opens and released when it closes.

## Operations

|                                                            [`krea2/image.generate`](docs/operations/krea2.md#krea2imagegenerate)                                                             |                                                     [`minimax_h3/video.generate`](docs/operations/minimax_h3.md#minimax_h3videogenerate)                                                     |                                              [`ace_step/audio.generate`](docs/operations/ace_step.md#ace_stepaudiogenerate)                                              |
| :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------: | :----------------------------------------------------------------------------------------------------------------------------------------------------------------------: |
| [<img src="docs/samples/krea2-image-generate/image.webp" alt="A painted desk at night with a lamp, a logbook and a sleeping cat" height="170">](docs/operations/krea2.md#krea2imagegenerate) | [<img src="docs/samples/minimax_h3-video-generate/video.webp" alt="A golden retriever running along a beach at sunset" height="170">](docs/operations/minimax_h3.md#minimax_h3videogenerate) | [<img src="docs/samples/ace_step-audio-generate/audio.webp" alt="The waveform of a lo-fi hip hop track" width="255">](docs/operations/ace_step.md#ace_stepaudiogenerate) |

| Operation            | Model families                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `image.generate`     | [`krea2`](docs/operations/krea2.md#krea2imagegenerate), [`moss_image`](docs/operations/moss_image.md#moss_imageimagegenerate), [`qwen_image2_1`](docs/operations/qwen_image2_1.md#qwen_image2_1imagegenerate), [`flux3`](docs/operations/flux3.md#flux3imagegenerate), [`z_image`](docs/operations/z_image.md#z_imageimagegenerate), [`ideogram4`](docs/operations/ideogram4.md#ideogram4imagegenerate), [`fibo2`](docs/operations/fibo2.md#fibo2imagegenerate), [`anima`](docs/operations/anima.md#animaimagegenerate) |
| `image.edit`         | [`minimax_h3_image`](docs/operations/minimax_h3_image.md#minimax_h3_imageimageedit), [`qwen_image2_1`](docs/operations/qwen_image2_1.md#qwen_image2_1imageedit), [`flux3`](docs/operations/flux3.md#flux3imageedit), [`fibo2`](docs/operations/fibo2.md#fibo2imageedit)                                                                                                                                                                                                                                                 |
| `image.upscale`      | [`kandinsky_imagesr`](docs/operations/kandinsky_imagesr.md#kandinsky_imagesrimageupscale), [`realesrgan`](docs/operations/realesrgan.md#realesrganimageupscale), [`real_cugan`](docs/operations/real_cugan.md#real_cuganimageupscale)                                                                                                                                                                                                                                                                                   |
| `image.enhance`      | [`nafnet`](docs/operations/nafnet.md#nafnetimageenhance)                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `image.colorize`     | [`ddcolor`](docs/operations/ddcolor.md#ddcolorimagecolorize)                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `image.geometry`     | [`moge3`](docs/operations/moge3.md#moge3imagegeometry), [`moge2`](docs/operations/moge2.md#moge2imagegeometry), [`depth_anything3`](docs/operations/depth_anything3.md#depth_anything3imagegeometry)                                                                                                                                                                                                                                                                                                                    |
| `image.matte`        | [`ben2`](docs/operations/ben2.md#ben2imagematte), [`birefnet`](docs/operations/birefnet.md#birefnetimagematte), [`vitmatte`](docs/operations/vitmatte.md#vitmatteimagematte)                                                                                                                                                                                                                                                                                                                                            |
| `image.segment`      | [`sam3_1`](docs/operations/sam3_1.md#sam3_1imagesegment), [`sam3`](docs/operations/sam3.md#sam3imagesegment), [`sam2_1`](docs/operations/sam2_1.md#sam2_1imagesegment), [`sam`](docs/operations/sam.md#samimagesegment)                                                                                                                                                                                                                                                                                                 |
| `image.detect`       | [`rf_detr`](docs/operations/rf_detr.md#rf_detrimagedetect)                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `image.detect_face`  | [`yunet`](docs/operations/yunet.md#yunetimagedetect_face)                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `image.pose`         | [`rtmw`](docs/operations/rtmw.md#rtmwimagepose), [`dwpose`](docs/operations/dwpose.md#dwposeimagepose)                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `image.lineart`      | [`anyline`](docs/operations/anyline.md#anylineimagelineart)                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `image.inpaint`      | [`lama`](docs/operations/lama.md#lamaimageinpaint)                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `image.embed`        | [`siglip2`](docs/operations/siglip2.md#siglip2imageembed), [`dinov2`](docs/operations/dinov2.md#dinov2imageembed)                                                                                                                                                                                                                                                                                                                                                                                                       |
| `image.caption`      | [`git`](docs/operations/git.md#gitimagecaption)                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `text.embed`         | [`siglip2`](docs/operations/siglip2.md#siglip2textembed), [`videoprism`](docs/operations/videoprism.md#videoprismtextembed)                                                                                                                                                                                                                                                                                                                                                                                             |
| `video.generate`     | [`minimax_h3`](docs/operations/minimax_h3.md#minimax_h3videogenerate), [`ltx2`](docs/operations/ltx2.md#ltx2videogenerate)                                                                                                                                                                                                                                                                                                                                                                                              |
| `video.upscale`      | [`seedvr2`](docs/operations/seedvr2.md#seedvr2videoupscale), [`relay_vsr`](docs/operations/relay_vsr.md#relay_vsrvideoupscale)                                                                                                                                                                                                                                                                                                                                                                                          |
| `video.interpolate`  | [`rife`](docs/operations/rife.md#rifevideointerpolate)                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `video.inpaint`      | [`fgt`](docs/operations/fgt.md#fgtvideoinpaint)                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `video.geometry`     | [`video_depth_anything`](docs/operations/video_depth_anything.md#video_depth_anythingvideogeometry)                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `video.reconstruct`  | [`depth_anything3`](docs/operations/depth_anything3.md#depth_anything3videovideoreconstruct)                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `video.shots`        | [`transnet2`](docs/operations/transnet2.md#transnet2videoshots)                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `video.segment`      | [`sam2_1`](docs/operations/sam2_1.md#sam2_1videosegment), [`sam3_1`](docs/operations/sam3_1.md#sam3_1videosegment)                                                                                                                                                                                                                                                                                                                                                                                                      |
| `video.track`        | [`rf_detr`](docs/operations/rf_detr.md#rf_detrvideotrack)                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `video.track_points` | [`cotracker3`](docs/operations/cotracker3.md#cotracker3videotrack_points)                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `video.embed`        | [`videoprism`](docs/operations/videoprism.md#videoprismvideoembed)                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `video.caption`      | [`git`](docs/operations/git.md#gitvatexvideocaption)                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `video.classify`     | [`videomae`](docs/operations/videomae.md#videomaevideoclassify)                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `audio.generate`     | [`stable_audio`](docs/operations/stable_audio.md#stable_audioaudiogenerate), [`ace_step`](docs/operations/ace_step.md#ace_stepaudiogenerate), [`yue2`](docs/operations/yue2.md#yue2audiogenerate), [`minimax_music3`](docs/operations/minimax_music3.md#minimax_music3audiogenerate), [`moss_soundeffect`](docs/operations/moss_soundeffect.md#moss_soundeffectaudiogenerate)                                                                                                                                           |
| `audio.speech`       | [`zonos2`](docs/operations/zonos2.md#zonos2audiospeech), [`fish_drama3`](docs/operations/fish_drama3.md#fish_drama3audiospeech), [`qwen3_tts`](docs/operations/qwen3_tts.md#qwen3_ttsaudiospeech), [`voxcpm2`](docs/operations/voxcpm2.md#voxcpm2audiospeech), [`zonos3`](docs/operations/zonos3.md#zonos3audiospeech), [`irodori_tts`](docs/operations/irodori_tts.md#irodori_ttsaudiospeech)                                                                                                                          |
| `audio.transcribe`   | [`qwen3_asr`](docs/operations/qwen3_asr.md#qwen3_asraudiotranscribe), [`cohere_asr2`](docs/operations/cohere_asr2.md#cohere_asr2audiotranscribe), [`moss_transcribe_diarize`](docs/operations/moss_transcribe_diarize.md#moss_transcribe_diarizeaudiotranscribe)                                                                                                                                                                                                                                                        |
| `audio.separate`     | [`bs_roformer`](docs/operations/bs_roformer.md#bs_roformeraudioseparate), [`htdemucs`](docs/operations/htdemucs.md#htdemucsaudioseparate)                                                                                                                                                                                                                                                                                                                                                                               |
| `audio.enhance`      | [`voice_isolator`](docs/operations/voice_isolator.md#voice_isolatoraudioenhance), [`sidon`](docs/operations/sidon.md#sidonaudioenhance)                                                                                                                                                                                                                                                                                                                                                                                 |
| `audio.beats`        | [`beat_this`](docs/operations/beat_this.md#beat_thisaudiobeats)                                                                                                                                                                                                                                                                                                                                                                                                                                                         |

Each family's page lists its inputs, parameters, default weights and their licenses. It also shows a sample request with its output for each operation.

## Run

The same method takes every operation.

### TypeScript

```ts
await using ggen = await GGen.open();

const { image } = await ggen.run("krea2/image.generate", {
  inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 },
});
await image.save("teapot.png");
```

### Python

```python
import ggen

with ggen.open() as g:
    teapot = g.run(
        "krea2/image.generate",
        inputs={"prompt": "A white ceramic teapot.", "width": 1280, "height": 720},
    )
    teapot.image.save("teapot.png")
```

### Ruby

```ruby
require "ggen"

GGen.open do |ggen|
  ggen.run("krea2/image.generate",
    inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 }) => { image: }
  image.save "teapot.png"
end
```

### PHP

```php
use GGen\GGen;

$ggen = GGen::open();

$teapot = $ggen->run('krea2/image.generate',
    inputs: ['prompt' => 'A white ceramic teapot.', 'width' => 1280, 'height' => 720]);
$teapot['image']->save('teapot.png');

$ggen->close();
```

### Go

```go
g, err := ggen.Open(ctx)
if err != nil {
	return err
}
defer g.Close()

teapot, err := g.Run(ctx, ggen.Krea2ImageGenerate{
	Inputs: ggen.Krea2ImageGenerateInputs{
		Prompt: "A white ceramic teapot.",
		Width:  1280,
		Height: 720,
	},
})
if err != nil {
	return err
}
return teapot.Image.Save("teapot.png")
```

### Rust

```rust
let ggen = GGen::open().await?;

let teapot = ggen
    .run(Krea2ImageGenerate {
        inputs: Krea2ImageGenerateInputs {
            prompt: "A white ceramic teapot.".into(),
            width: 1280,
            height: 720,
        },
        ..Default::default()
    })
    .await?;
teapot.image.save("teapot.png").await?;
```

### C#

```csharp
await using var ggen = await GGenSession.OpenAsync();

var teapot = await ggen.RunAsync(new Krea2ImageGenerate
{
    Inputs = new() { Prompt = "A white ceramic teapot.", Width = 1280, Height = 720 },
});
await teapot.Image.SaveAsync("teapot.png");
```

### C++

```cpp
auto g = ggen::GGen::open();

auto teapot = g.run("krea2/image.generate", {
    .inputs = {{"prompt", "A white ceramic teapot."}, {"width", 1280}, {"height", 720}},
});
teapot.at("image").save("teapot.png");
```

### Java

```java
try (var ggen = GGen.open()) {
  var teapot =
      ggen.run(
          new Krea2ImageGenerate()
              .inputs(
                  new Krea2ImageGenerate.Inputs()
                      .prompt("A white ceramic teapot.")
                      .width(1280)
                      .height(720)));
  teapot.image().save("teapot.png");
}
```

### Unity

```csharp
await using var ggen = await GGenUnity.OpenAsync();

var speech = await ggen.RunAsync(new Qwen3TtsAudioSpeech
{
    Inputs = new()
    {
        Prompt = "The gate is closed until dawn.",
        References = { new("guard.wav", "Halt. Who goes there?") },
    },
});
audioSource.PlayOneShot(await speech.Audio.ToAudioClipAsync());
```

### Unreal

```cpp
UGGenSession::Open(FGGenOptions(), [this](UGGenSession::FOpenResult&& Opened)
{
    if (Opened.HasError())
    {
        return;
    }
    Session = Opened.GetValue();
    FGGenRequest Request(
        TEXT("moss_soundeffect/audio.generate"),
        TEXT(R"({"prompt": "A heavy wooden door creaks open."})"));
    Session->Run(Request, [this](UGGenSession::FRunResult&& Result)
    {
        FGGenError Error;
        if (Result.HasValue())
        {
            const FGGenOutput* Audio = Result.GetValue().FindByType(TEXT("audio"));
            UGameplayStatics::PlaySound2D(this, UGGenOutputs::ToSoundWave(*Audio, Error));
        }
    });
});
```

### Docker

```sh
docker run --rm --gpus all -v ./models:/models -v .:/out ghcr.io/shiwano/ggen:<version>-cuda \
  run krea2/image.generate --prompt "A white ceramic teapot." -o teapot.png
```

### Shell

```sh
ggen run krea2/image.generate \
  --prompt "A white ceramic teapot." --width 1280 --height 720 -o teapot.png
```

`ggen run <kind> --help` lists the kind's inputs and params as flags.

## Output formats

`formats` chooses what a video or audio job returns. Each [operation page](docs/operations/) lists the outputs.

- Audio is WAV, or Ogg Vorbis with `{ audio: "ogg" }`.
- A video is WebM with its audio inside. `{ images: "png" }` returns every frame, `{ image: "png", frame: 0 }` one frame, and `{ audio: "wav" }` the audio alone.
- `frames` returns those frames as PNG beside the video. `-1` is the last frame.

To continue a video, start the next one from its last frame:

```ts
const first = await ggen.run("ltx2/video.generate", {
  inputs: { prompt: "A paper boat drifts down a street.", width: 768, height: 448 },
  formats: { video: "webm", frames: [-1] },
});
const next = await ggen.run("ltx2/video.generate", {
  inputs: {
    prompt: "The boat reaches the sea.",
    width: 768,
    height: 448,
    images: [first.frames.items[0]!.file],
  },
});
await first.video.save("first.webm");
await next.video.save("next.webm");
```

Every output, such as `image`, `video` or one of `frames.items`, is a file on your machine, and its `file` is the absolute path. Pass it to the next job as above, or open it like any other file.

The file is temporary: it is removed an hour after its job ends, or when `ggen` closes if that is sooner. To keep it, call `save(path)`, which moves it there. To change the hour, set `outputTtl` in seconds:

```ts
await using ggen = await GGen.open({ outputTtl: 86400 });
```

## Progress, logs, cancellation, and seeds

```ts
await using ggen = await GGen.open({
  onDownload: ({ completed, total }) => console.log(`${Math.floor((completed / total) * 100)}%`),
});

const controller = new AbortController();

const { image, request } = await ggen.run("krea2/image.generate", {
  inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 },
  params: { seed: 1234567, steps: 8 },
  onProgress: ({ status, fraction }) =>
    console.log(status, fraction === null ? "…" : `${Math.floor(fraction * 100)}%`),
  onLog: ({ level, message }) => level !== "debug" && console.error(level, message),
  signal: controller.signal,
});
console.log(request.params.seed);
```

## Files

The binary goes to `<binaryDir>/<version>` and the weights to `modelDir`, by default `~/.cache/ggen/bin` and `~/.cache/ggen/models` on every OS. `$XDG_CACHE_HOME` replaces `~/.cache` when set, `GGEN_BINARY_DIR` replaces `~/.cache/ggen/bin`, and `GGEN_MODEL_DIR` replaces `~/.cache/ggen/models`. After downloading a binary, the client removes the other versions' directories in `binaryDir`; `pruneBinaries: false` keeps them.

`fetch` downloads the weights ahead of time.

```ts
await ggen.fetch("krea2/image.generate", {
  onProgress: ({ fraction }) => console.log(fraction),
});
```

Weights in a gated Hugging Face repository, such as those of `flux3` and `ltx2`, need its terms accepted on Hugging Face and `HF_TOKEN` set. Weights on Civitai that require a login need `CIVITAI_TOKEN` set.

## Custom weights and LoRAs

`components` replaces the default weights of a kind, keyed by the names on its [operation page](docs/operations/). A `file` is relative to `modelDir`; with `url`, a missing file is downloaded. `loras` sets the LoRA adapters of a component, in place of its default ones; `[]` removes them, and so does a `file` without `loras`. `fetch` and `bundle` take the same `components`.

```ts
await ggen.run("krea2/image.generate", {
  inputs: { prompt, width: 1280, height: 720 },
  components: {
    vae: { file: "my/vae.safetensors" },
    diffusionModel: {
      loras: [
        { file: "loras/watercolor.safetensors", url: "https://example.com/watercolor.safetensors" },
      ],
    },
  },
});
```

## Ship with an app

Ship ggen and the weights with a desktop app or a game. `GGen.bundle` writes the binary and the weights at build time; the library picks the backend that runs on the user's machine.

```ts
await GGen.bundle({
  models: ["minimax_h3:ref2va/video.generate", "krea2/image.generate"],
  platform: "windows-x86_64",
  backends: ["vulkan", "cpu"],
  binaryDir: "dist/ggen",
  modelDir: "dist/models",
});
```

With `verify: true`, `GGen.bundle` recomputes the SHA-256 of each weight already in `modelDir`.

The app opens them at run time:

```ts
await using ggen = await GGen.open({
  binaryDir: join(process.resourcesPath, "ggen"),
  modelDir: join(process.resourcesPath, "models"),
  download: false,
});
```

## Run on a server

Run one server and pass its URL from every process. The model stays loaded between processes, and jobs run one at a time. The server must be the version the package pins.

`GGen.serve()` takes the options of `GGen.open()` except `outputTtl`.

```ts
const server = await GGen.serve({
  host: "0.0.0.0",
  port: 8080,
  apiKey: process.env.GGEN_API_KEY,
});
await server.exited;
```

The release binary does the same:

```sh
GGEN_API_KEY=... ggen serve --host 0.0.0.0 --port 8080
```

From every process:

```ts
await using ggen = await GGen.open({
  url: "http://gpu-host:8080",
  apiKey: process.env.GGEN_API_KEY,
});
```

`ggen serve` exposes an HTTP API, defined in [openapi.json](openapi.json) and served at `GET /v1/openapi.json`, for languages without a client.

### On a rented GPU

A [provider](#rented-gpus)'s option, such as `runpod`, starts the server on a rented GPU and stops it when `ggen` closes.

```ts
await using ggen = await GGen.open({
  runpod: { gpu: ["NVIDIA A40", "NVIDIA L40S"] },
  onProvision: ({ status, elapsedMs }) => console.log(status, elapsedMs),
});
```

### With Docker

The image is `ghcr.io/shiwano/ggen:<version>-cuda` or `-cpu`, and keeps the weights in `/models`. On Linux, the `cuda` image needs the [NVIDIA Container Toolkit](https://docs.nvidia.com/datacenter/cloud-native/container-toolkit/). Its default command is `ggen serve` on port 8080:

```sh
docker run --gpus all -p 8080:8080 -v ./models:/models -e GGEN_API_KEY=... \
  ghcr.io/shiwano/ggen:<version>-cuda
```

## Used by

- [konte](https://github.com/shiwano/konte): Video production run by a coding agent such as Claude Code or Codex.

Pull requests adding other apps and tools that use ggen are welcome.

## Engines

ggen runs these engines behind one job queue:

- [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) at [`master-1288-addada6`](https://github.com/leejet/stable-diffusion.cpp/tree/addada676a2a1f23b49c69ad416185b72b74084d)
- [audio.cpp](https://github.com/0xShug0/audio.cpp) at [`v0.9.9`](https://github.com/0xShug0/audio.cpp/tree/488cdc6f4b2e16ce01f000c5d93e717e70c0ff76)
- [imaging.cpp](https://github.com/shiwano/imaging.cpp) at [`b377c72abd15`](https://github.com/shiwano/imaging.cpp/tree/b377c72abd15dd1a3f32d2d84c102b029cf74f58)

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) to build ggen from source and run its tests.

## License

[MIT](LICENSE)
