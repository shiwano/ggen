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

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

With `runpod`, the session starts the server on a [Runpod](https://github.com/shiwano/ggen/blob/main/docs/providers/runpod.md) Pod with your `RUNPOD_API_KEY`, relays jobs to it, and stops it when the session closes:

```ts
await using ggen = await GGen.open({
  runpod: { gpu: ["NVIDIA A40", "NVIDIA L40S"] },
  onProvision: ({ status, elapsedMs }) => console.log(status, elapsedMs),
});
```

Sessions given the same `name` share a Pod, and the last one to close stops it. If the process is killed, the Pod stops once no one has used it for `unusedTimeout` seconds (300 by default, at least 60). `GGen.instances()` lists the Pods ggen started, and `GGen.stopInstances()` stops those not in use, or every one with `force: true`.

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
