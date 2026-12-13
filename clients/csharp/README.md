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

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

## On a rented GPU

`Runpod` starts the server on a [Runpod](https://www.runpod.io) Pod with your own `RUNPOD_API_KEY`, relays the session to it, and stops it when the session closes.

```csharp
await using var ggen = await GGenSession.OpenAsync(new GGenOptions
{
    Runpod = new GGenRunpodOptions { Gpu = ["NVIDIA A40", "NVIDIA L40S"] },
    ProvisionProgress = new Progress<GGenProvision>(p => Console.WriteLine($"{p.Status} {p.ElapsedMs}")),
});
```

Sessions given the same `Name` share a Pod, and the last one to close stops it. If ggen itself is killed, the Pod stops once no one has used it for `UnusedTimeout` seconds (300 by default, at least 60). `GGenSession.ListInstancesAsync()` lists the Pods ggen started, and `GGenSession.StopInstancesAsync()` stops those not in use, or every one with `force: true`.

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
