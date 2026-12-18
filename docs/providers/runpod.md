# Runpod

The `runpod` option starts the session's server on a Runpod Pod, relays the session to it, and stops the Pod when the session closes. Runpod bills your account for the Pod by the second from its creation until it stops, and creates one only when the balance covers an hour of it.

Create an API key on the [API keys page](https://console.runpod.io/user/credentials?tab=api-key) with Read and Write on Pods, and set it as `RUNPOD_API_KEY`:

```ts
import { GGen } from "@shiwano/ggen";

await using ggen = await GGen.open({
  runpod: { gpu: ["NVIDIA A40", "NVIDIA L40S"] },
  onProvision: ({ status, elapsedMs }) => console.log(status, elapsedMs),
});

const { image } = await ggen.generate("krea2/image.generate", {
  inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 },
});
await image.save("teapot.png");
```

The Pod is created in Secure Cloud on the first of the GPUs Runpod can place, and runs the `cuda` image of the version the client pins, with `HF_TOKEN` and `CIVITAI_TOKEN` passed when set. A new Pod takes about a minute to start and downloads the weights its jobs need, about a minute for 20 GB.

## Options

| Option          | Default          | Description                                                                                                         |
| --------------- | ---------------- | ------------------------------------------------------------------------------------------------------------------- |
| `gpu`           | —                | [GPU IDs](https://docs.runpod.io/references/gpu-types), such as `NVIDIA A40`                                        |
| `name`          | random           | The Pod is `ggen-<name>`, [shared](#sharing-a-pod) by sessions with the same name. `[a-z0-9-]`, up to 32 characters |
| `containerDisk` | 100              | GB of the disk that holds the weights                                                                               |
| `unusedTimeout` | 300              | Seconds the Pod stays after ggen is killed, at least 60                                                             |
| `apiKey`        | `RUNPOD_API_KEY` | The API key                                                                                                         |

The other [clients](../../README.md#install) take the same options under their language's names, such as `container_disk` in Python.

## Sharing a Pod

Sessions given the same `name` share one Pod, and the last one to close stops it. A Pod of that name is reused when its image, GPU, disk, tokens and `apiKey` fit, which skips the start and the weights already downloaded; otherwise it is replaced unless in use.

If ggen is killed, its Pod stops once no session or job has used it for `unusedTimeout` seconds, and Runpod bills it until then. A reused Pod keeps the `unusedTimeout` it was created with.

## Opening a Pod from other processes

`apiKey` sets the Pod's `GGEN_API_KEY`; without it, a new Pod gets a random key and a reused Pod keeps its own. `GGen.instances()` gives the Pod's `url`, which a process without `RUNPOD_API_KEY` opens with that key while the session that started the Pod is open:

```ts
await using owner = await GGen.open({
  runpod: { gpu: ["NVIDIA A40"], name: "my-app" },
  apiKey: process.env.GGEN_API_KEY,
});
const instance = (await GGen.instances()).find(({ name }) => name === "my-app");
console.log(instance?.url);
```

```ts
await using ggen = await GGen.open({
  url: process.env.GGEN_URL!,
  apiKey: process.env.GGEN_API_KEY,
});
```

## Listing and stopping Pods

`GGen.instances()` lists the Pods ggen started, and `GGen.stopInstances()` stops those not in use, or every one with `force: true`:

```ts
console.log(await GGen.instances());
await GGen.stopInstances({ names: ["my-app"] });
```

## Errors

No capacity on any of the GPUs, a balance too low and a wrong API key fail the session with `PROVIDER_FAILED`, whose message tells them apart.
