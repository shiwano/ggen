# ggen (WIP)

Image, video, and audio generation as a library. Your app installs it, starts it, and calls it on the GPU of the machine it runs on. Nobody sets up anything.

```ts
import { GGen } from "@shiwano/ggen";

await using ggen = await GGen.open();

const { image } = await ggen.generate("krea2/image.generate", {
  inputs: {
    prompt: "A white ceramic teapot on a blue linen cloth in afternoon light.",
    width: 1280,
    height: 720,
  },
});
await image.save("teapot.png");

const { audio } = await ggen.generate("qwen3_tts/audio.speech", {
  inputs: {
    prompt: "How are you today?",
    audios: ["voice.wav"],
    referenceText: "Good morning.",
  },
});
await audio.save("speech.wav");
```

`GGen.open()` downloads the ggen binary for your platform on first use and starts it, and a generation downloads the weights it needs. ggen runs, and keeps the model loaded, for as long as the object lives.

- **Nothing to set up.** No Python environment, and no second app to keep running.
- **No platform lock-in.** No account, no API key, no per-call billing, no vendor app, agent, skill, or MCP server.
- **No workflow graphs.** One request is one generation. Chaining, prompts, and editing belong to your app.
- **Nothing drifts.** The same library version gives the same results.

## Install

| Language                          | Install                                                               | Requires                     |
| --------------------------------- | --------------------------------------------------------------------- | ---------------------------- |
| [TypeScript](clients/typescript/) | `npm install @shiwano/ggen`                                           | Node.js 22+                  |
| [Python](clients/python/)         | `pip install ggen-py`                                                 | Python 3.11+                 |
| [Ruby](clients/ruby/)             | `gem install ggen`                                                    | Ruby 3.3+                    |
| [PHP](clients/php/)               | `composer require shiwano/ggen`                                       | PHP 8.3+                     |
| [Go](clients/go/)                 | `go get github.com/shiwano/ggen/clients/go`                           | Go 1.27+                     |
| [Rust](clients/rust/)             | `cargo add ggen-rs`                                                   | Rust 1.89+                   |
| [C#](clients/csharp/)             | `dotnet add package GGen`                                             | .NET 8+ or .NET Standard 2.1 |
| [C++](clients/cpp/)               | CMake `FetchContent`                                                  | C++20, CMake 3.21+           |
| [Java](clients/java/)             | `io.github.shiwano:ggen` from Maven Central                           | Java 21+                     |
| [Unity](clients/unity/)           | `io.github.shiwano.ggen.unity` from npm                               | Unity 6000.0+                |
| [Unreal](clients/unreal/)         | `GGen` plugin from the releases                                       | Unreal Engine 5.5+           |
| Shell                             | [Download a release](https://github.com/shiwano/ggen/releases/latest) | —                            |

## Hardware

| Backend | GPU                                                         | Driver                                                                                            |
| ------- | ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| CUDA    | NVIDIA, compute capability 7.5 or later                     | Supports CUDA 12                                                                                  |
| ROCm    | AMD `gfx1100`, `gfx1101`, `gfx1151`, `gfx1200` or `gfx1201` | Linux: `amdgpu` with access to `/dev/kfd`.<br>Windows: one that provides `amdhip64_7.dll` (HIP 7) |
| Vulkan  | Vulkan 1.2 with 16-bit storage buffers                      | —                                                                                                 |
| Metal   | Apple silicon                                               | —                                                                                                 |
| CPU     | —                                                           | —                                                                                                 |

ggen runs on Linux x86_64 and Windows x64 (CUDA, ROCm, Vulkan, CPU) and macOS arm64 (Metal). It picks the first of CUDA, ROCm, Vulkan and CPU that the machine can run; `backend` and `device` pick another from those `GGen.devices()` lists.

## Generate

The same method takes every operation. Inputs that reference media take a file path.

### TypeScript

```ts
await using ggen = await GGen.open();

const { image } = await ggen.generate("krea2/image.generate", {
  inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 },
});
await image.save("teapot.png");

const { video } = await ggen.generate("ltx2/video.generate", {
  inputs: {
    prompt: "Steam rises from the spout of the teapot.",
    images: ["teapot.png"],
    width: 768,
    height: 448,
  },
});
await video.save("teapot.webm");
```

### Python

```python
import ggen

with ggen.open() as g:
    teapot = g.generate(
        "krea2/image.generate",
        inputs={"prompt": "A white ceramic teapot.", "width": 1280, "height": 720},
    )
    teapot.image.save("teapot.png")

    steam = g.generate(
        "ltx2/video.generate",
        inputs={
            "prompt": "Steam rises from the spout of the teapot.",
            "images": ["teapot.png"],
            "width": 768,
            "height": 448,
        },
    )
    steam.video.save("teapot.webm")
```

### Ruby

```ruby
require "ggen"

GGen.open do |ggen|
  result = ggen.generate("krea2/image.generate",
    inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 })
  result[:image].save("teapot.png")

  result = ggen.generate("ltx2/video.generate",
    inputs: {
      prompt: "Steam rises from the spout of the teapot.",
      images: ["teapot.png"],
      width: 768,
      height: 448,
    })
  result[:video].save("teapot.webm")
end
```

### PHP

```php
use GGen\GGen;

$ggen = GGen::open();

$teapot = $ggen->generate('krea2/image.generate',
    inputs: ['prompt' => 'A white ceramic teapot.', 'width' => 1280, 'height' => 720]);
$teapot['image']->save('teapot.png');

$steam = $ggen->generate('ltx2/video.generate',
    inputs: [
        'prompt' => 'Steam rises from the spout of the teapot.',
        'images' => ['teapot.png'],
        'width' => 768,
        'height' => 448,
    ]);
$steam['video']->save('teapot.webm');

$ggen->close();
```

### Go

```go
g, err := ggen.Open(ctx)
if err != nil {
	return err
}
defer g.Close()

teapot, err := g.Generate(ctx, ggen.Krea2ImageGenerate{
	Inputs: ggen.Krea2ImageGenerateInputs{
		Prompt: "A white ceramic teapot.",
		Width:  1280,
		Height: 720,
	},
})
if err != nil {
	return err
}
if err := teapot.Image.Save("teapot.png"); err != nil {
	return err
}

steam, err := g.Generate(ctx, ggen.Ltx2VideoGenerate{
	Inputs: ggen.Ltx2VideoGenerateInputs{
		Prompt: "Steam rises from the spout of the teapot.",
		Images: []ggen.Media{{Path: "teapot.png"}},
		Width:  768,
		Height: 448,
	},
})
if err != nil {
	return err
}
return steam.Video.Save("teapot.webm")
```

### Rust

```rust
let ggen = GGen::open().await?;

let teapot = ggen
    .generate(Krea2ImageGenerate {
        inputs: Krea2ImageGenerateInputs {
            prompt: "A white ceramic teapot.".into(),
            width: 1280,
            height: 720,
        },
        ..Default::default()
    })
    .await?;
teapot.image.save("teapot.png").await?;

let steam = ggen
    .generate(Ltx2VideoGenerate {
        inputs: Ltx2VideoGenerateInputs {
            prompt: "Steam rises from the spout of the teapot.".into(),
            images: vec!["teapot.png".into()],
            width: 768,
            height: 448,
            ..Default::default()
        },
        ..Default::default()
    })
    .await?;
if let Some(video) = steam.video {
    video.save("teapot.webm").await?;
}
```

### C#

```csharp
await using var ggen = await GGenSession.OpenAsync();

var teapot = await ggen.GenerateAsync(new Krea2ImageGenerate
{
    Inputs = new() { Prompt = "A white ceramic teapot.", Width = 1280, Height = 720 },
});
await teapot.Image.SaveAsync("teapot.png");

var steam = await ggen.GenerateAsync(new Ltx2VideoGenerate
{
    Inputs = new()
    {
        Prompt = "Steam rises from the spout of the teapot.",
        Images = ["teapot.png"],
        Width = 768,
        Height = 448,
    },
});
await steam.Video!.SaveAsync("teapot.webm");
```

### C++

```cpp
auto g = ggen::GGen::open();

auto teapot = g.generate("krea2/image.generate", {
    .inputs = {{"prompt", "A white ceramic teapot."}, {"width", 1280}, {"height", 720}},
});
teapot.at("image").save("teapot.png");

auto steam = g.generate("ltx2/video.generate", {
    .inputs = {
        {"prompt", "Steam rises from the spout of the teapot."},
        {"images", {"teapot.png"}},
        {"width", 768},
        {"height", 448},
    },
});
steam.at("video").save("teapot.webm");
```

### Java

```java
try (var ggen = GGen.open()) {
  var teapot =
      ggen.generate(
          new Krea2ImageGenerate()
              .inputs(
                  new Krea2ImageGenerate.Inputs()
                      .prompt("A white ceramic teapot.")
                      .width(1280)
                      .height(720)));
  teapot.image().save("teapot.png");

  var steam =
      ggen.generate(
          new Ltx2VideoGenerate()
              .inputs(
                  new Ltx2VideoGenerate.Inputs()
                      .prompt("Steam rises from the spout of the teapot.")
                      .images("teapot.png")
                      .width(768)
                      .height(448)));
  steam.video().save("teapot.webm");
}
```

### Unity

```csharp
await using var ggen = await GGenUnity.OpenAsync();

var speech = await ggen.GenerateAsync(new Qwen3TtsAudioSpeech
{
    Inputs = new()
    {
        Prompt = "The gate is closed until dawn.",
        Audios = { "guard.wav" },
        ReferenceText = "Halt. Who goes there?",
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
    Session->Generate(Request, [this](UGGenSession::FGenerateResult&& Result)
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

### Shell

```sh
ggen run krea2/image.generate \
  --prompt "A white ceramic teapot." --width 1280 --height 720 -o teapot.png
```

## Progress, logs, cancellation, and seeds

```ts
const controller = new AbortController();

const { image, request } = await ggen.generate("krea2/image.generate", {
  inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 },
  params: { seed: 1234567, steps: 8 },
  onProgress: ({ status, fraction }) =>
    console.log(status, fraction === null ? "…" : `${Math.floor(fraction * 100)}%`),
  onLog: ({ level, message }) => level !== "debug" && console.error(level, message),
  signal: controller.signal,
});
console.log(request.params.seed);
```

## Operations

| Operation        | Model families                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `image.generate` | [`krea2`](docs/operations/krea2.md#krea2imagegenerate), [`moss_image`](docs/operations/moss_image.md#moss_imageimagegenerate), [`qwen_image_2_1`](docs/operations/qwen_image_2_1.md#qwen_image_2_1imagegenerate), [`flux3`](docs/operations/flux3.md#flux3imagegenerate), [`z_image`](docs/operations/z_image.md#z_imageimagegenerate), [`ideogram4`](docs/operations/ideogram4.md#ideogram4imagegenerate), [`fibo2`](docs/operations/fibo2.md#fibo2imagegenerate), [`anima`](docs/operations/anima.md#animaimagegenerate) |
| `image.edit`     | [`minimax_h3_image`](docs/operations/minimax_h3_image.md#minimax_h3_imageimageedit), [`qwen_image_2_1`](docs/operations/qwen_image_2_1.md#qwen_image_2_1imageedit), [`flux3`](docs/operations/flux3.md#flux3imageedit), [`fibo2`](docs/operations/fibo2.md#fibo2imageedit)                                                                                                                                                                                                                                                 |
| `image.upscale`  | [`kandinsky_imagesr`](docs/operations/kandinsky_imagesr.md#kandinsky_imagesrimageupscale)                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `video.generate` | [`minimax_h3`](docs/operations/minimax_h3.md#minimax_h3videogenerate), [`ltx2`](docs/operations/ltx2.md#ltx2videogenerate)                                                                                                                                                                                                                                                                                                                                                                                                 |
| `video.upscale`  | [`seedvr2`](docs/operations/seedvr2.md#seedvr2videoupscale), [`relay_vsr`](docs/operations/relay_vsr.md#relay_vsrvideoupscale)                                                                                                                                                                                                                                                                                                                                                                                             |
| `audio.generate` | [`stable_audio`](docs/operations/stable_audio.md#stable_audioaudiogenerate), [`ace_step`](docs/operations/ace_step.md#ace_stepaudiogenerate), [`yue2`](docs/operations/yue2.md#yue2audiogenerate), [`minimax_music3`](docs/operations/minimax_music3.md#minimax_music3audiogenerate), [`moss_soundeffect`](docs/operations/moss_soundeffect.md#moss_soundeffectaudiogenerate)                                                                                                                                              |
| `audio.speech`   | [`zonos2`](docs/operations/zonos2.md#zonos2audiospeech), [`fish_drama3`](docs/operations/fish_drama3.md#fish_drama3audiospeech), [`qwen3_tts`](docs/operations/qwen3_tts.md#qwen3_ttsaudiospeech), [`zonos3`](docs/operations/zonos3.md#zonos3audiospeech), [`voxcpm2`](docs/operations/voxcpm2.md#voxcpm2audiospeech), [`irodori_tts`](docs/operations/irodori_tts.md#irodori_ttsaudiospeech)                                                                                                                             |

Each family's page lists its inputs, parameters, default weights and their licenses. The [request examples](examples/requests/) cover every kind.

## Files

The binary goes to `binaryDir` and the weights to `modelDir`, by default `~/.cache/ggen/bin/<version>` and `~/.cache/ggen/models` on every OS. `$XDG_CACHE_HOME` replaces `~/.cache` when set, and `GGEN_CACHE_DIR` replaces `~/.cache/ggen`.

`fetch` downloads the weights ahead of time.

```ts
await ggen.fetch("krea2/image.generate");
```

Weights in a gated Hugging Face repository, such as those of `flux3` and `ltx2`, need its terms accepted on Hugging Face and `HF_TOKEN` set.

## Other weights

`components` replaces the default weights of a kind, keyed by the names on its [operation page](docs/operations/). A `file` is relative to `modelDir`; with `url`, a missing file is downloaded. `loras` adds LoRA adapters to a model. `fetch` and `bundle` take the same `components`.

```ts
await ggen.generate("krea2/image.generate", {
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

Ship ggen and the weights with a desktop app or a game. `GGen.bundle` writes both directories at build time; the library picks the backend that runs on the user's machine.

```ts
await GGen.bundle({
  models: ["minimax_h3:ref2va/video.generate", "krea2/image.generate"],
  platform: "windows-x86_64",
  backends: ["vulkan", "cpu"],
  binaryDir: "dist/ggen",
  modelDir: "dist/models",
});
```

With `verify: true`, `GGen.bundle` computes the SHA-256 of each weight already in `modelDir` instead of trusting its record.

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

`GGen.serve()` takes the options of `GGen.open()`.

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
GGEN_API_KEY=... ggen serve --host 0.0.0.0 --port 8080 --api-key-env GGEN_API_KEY
```

From every process:

```ts
await using ggen = await GGen.open({
  url: "http://gpu-host:8080",
  apiKey: process.env.GGEN_API_KEY,
});
```

`ggen serve` exposes an HTTP API, defined in [openapi.json](openapi.json) and served at `GET /v1/openapi.json`, for languages without a client.

## Engines

ggen runs [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) and [audio.cpp](https://github.com/0xShug0/audio.cpp) behind one job queue.

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) to build ggen from source and run its tests.

## License

[MIT](LICENSE)
