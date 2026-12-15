# ggen for Unity

Image, video, and audio generation for Unity 6. `GGenUnity.OpenAsync()` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

It is published to npm. Add the registry to `Packages/manifest.json`, then install `io.github.shiwano.ggen.unity` from My Registries in the Package Manager:

```json
{
  "scopedRegistries": [
    {
      "name": "npmjs",
      "url": "https://registry.npmjs.org",
      "scopes": ["io.github.shiwano"]
    }
  ]
}
```

It is the [C# client](https://github.com/shiwano/ggen/tree/main/clients/csharp) with conversions to Unity assets.

```csharp
using GGen;
using UnityEngine;
using UnityEngine.Video;

public class Teapot : MonoBehaviour
{
    public Renderer cloth;
    public AudioSource voice;
    public VideoPlayer steam;

    private GGenSession ggen;

    private async void Start()
    {
        ggen = await GGenUnity.OpenAsync();

        var teapot = await ggen.GenerateAsync(new Krea2ImageGenerate
        {
            Inputs = new() { Prompt = "A white ceramic teapot on a blue linen cloth.", Width = 1280, Height = 720 },
        });
        cloth.material.mainTexture = teapot.Image.ToTexture2D();

        var speech = await ggen.GenerateAsync(new Qwen3TtsAudioSpeech
        {
            Inputs = new() { Prompt = "The tea is ready." },
        });
        voice.PlayOneShot(await speech.Audio.ToAudioClipAsync());

        var video = await ggen.GenerateAsync(new Ltx2VideoGenerate
        {
            Inputs = new() { Prompt = "Steam rises from the spout.", Images = new() { teapot.Image.Path }, Width = 768, Height = 448 },
        });
        steam.url = video.Video!.Path;
        steam.Play();
    }

    private void OnDestroy() => ggen?.Dispose();
}
```

Awaited on the main thread, a job completes and reports progress there. `ToTexture2D` and `ToAudioClipAsync` run on the main thread. An output's file, which `VideoPlayer` plays from `Path`, is removed when the session closes; `SaveAsync` keeps it.

ggen runs until the session is disposed. A session left open in play mode closes when play mode ends, and every session closes before an assembly reload.

It runs in the editor and in standalone players on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

## Use in the editor

An editor script generates assets the same way, in edit mode. Save the output and import it:

```csharp
await using var ggen = await GGenUnity.OpenAsync();

var result = await ggen.GenerateAsync(new Krea2ImageGenerate
{
    Inputs = new() { Prompt = "A mossy stone wall, seamless texture.", Width = 1024, Height = 1024 },
});
await result.Image.SaveAsync("Assets/Generated/wall.png");
AssetDatabase.ImportAsset("Assets/Generated/wall.png");
```

A script change reloads the assemblies, which closes the session and cancels its jobs. `EditorApplication.LockReloadAssemblies()` holds the reload until `EditorApplication.UnlockReloadAssemblies()`.

## Ship with a game

In a player whose `StreamingAssets/ggen/bin/<version>` holds a backend of its platform, `GGenUnity.OpenAsync()` runs ggen from it, with the weights in `StreamingAssets/ggen/models`, and downloads nothing. An editor script writes both for one platform:

```csharp
await GGenSession.BundleAsync(new GGenBundleOptions
{
    Models = { "krea2/image.generate", "qwen3_tts/audio.speech" },
    Platform = "windows-x86_64",
    Backends = { GGenBackend.Vulkan, GGenBackend.Cpu },
    BinaryDir = GGenUnity.BundledBinaryDir,
    ModelDirs = { GGenUnity.BundledModelDir },
});
```

In the editor, `GGenUnity.OpenAsync()` uses the cache. To try the bundle there, pass it:

```csharp
await GGenUnity.OpenAsync(new GGenOptions
{
    BinaryDir = GGenUnity.BundledBinaryDir,
    ModelDirs = { GGenUnity.BundledModelDir },
    Download = false,
});
```

A macOS or Linux player built on Windows loses the executable bit of ggen; `GGenUnity.OpenAsync()` sets it again where the player's files are writable.

## System.Text.Json

The package includes `System.Text.Json` and the assemblies it depends on. If the project has them from elsewhere, add `GGEN_EXTERNAL_SYSTEM_TEXT_JSON` to the scripting define symbols to leave out the package's copies.

The operations, progress and cancellation, and where the files go are in the [ggen README](https://github.com/shiwano/ggen#readme).

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE). The .NET assemblies in `Plugins/` are MIT; the package holds their notices in `Third Party Notices.md`.
