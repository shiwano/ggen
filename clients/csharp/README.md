# GGen

Image, video, and audio generation for .NET. `GGenSession.OpenAsync()` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```sh
dotnet add package GGen
```

It targets .NET Standard 2.1 and .NET 8.

```csharp
using GGen;

await using var ggen = await GGenSession.OpenAsync();

var result = await ggen.GenerateAsync(new Krea2ImageGenerate
{
    Inputs = new()
    {
        Prompt = "A white ceramic teapot on a blue linen cloth in afternoon light.",
        Width = 1280,
        Height = 720,
    },
});
await result.Image.SaveAsync("teapot.png");
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Linux arm64 (CUDA, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

A [provider](https://github.com/shiwano/ggen#rented-gpus)'s option starts the server on a rented GPU, relays the session to it, and stops it when the session closes.

```csharp
await using var ggen = await GGenSession.OpenAsync(new GGenOptions
{
    Runpod = new GGenRunpodOptions { Gpu = ["NVIDIA A40", "NVIDIA L40S"] },
    ProvisionProgress = new Progress<GGenProvision>(p => Console.WriteLine($"{p.Status} {p.ElapsedMs}")),
});
```

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
