# @shiwano/ggen

Image, video, and audio generation for TypeScript. `GGen.open()` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```sh
npm install @shiwano/ggen
```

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
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Linux arm64 (CUDA, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

A [provider](https://github.com/shiwano/ggen#rented-gpus)'s option starts the server on a rented GPU, relays the session to it, and stops it when the session closes.

```ts
await using ggen = await GGen.open({
  runpod: { gpu: ["NVIDIA A40", "NVIDIA L40S"] },
  onProvision: ({ status, elapsedMs }) => console.log(status, elapsedMs),
});
```

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
