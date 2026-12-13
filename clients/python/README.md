# ggen-py

Image, video, and audio generation for Python. `ggen.open` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```sh
pip install ggen-py
```

```python
import ggen

with ggen.open() as g:
    result = g.generate(
        "krea2/image.generate",
        inputs={
            "prompt": "A white ceramic teapot on a blue linen cloth in afternoon light.",
            "width": 1280,
            "height": 720,
        },
    )
    result.image.save("teapot.png")
```

With asyncio:

```python
import asyncio

import ggen


async def main() -> None:
    async with ggen.open_async() as g:
        result = await g.generate(
            "krea2/image.generate",
            inputs={"prompt": "A white ceramic teapot.", "width": 1280, "height": 720},
        )
        await result.image.save_async("teapot.png")


asyncio.run(main())
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

A session belongs to the process that opened it; in a forked child it raises `ggen.GGenError` with the code `PROCESS_EXITED`. Under a server that forks workers, such as Gunicorn, open one in each worker:

```python
import os
import threading

import ggen

_lock = threading.Lock()
_session: tuple[int, ggen.GGen] | None = None


def session() -> ggen.GGen:
    global _session
    with _lock:
        if _session is None or _session[0] != os.getpid():
            _session = (os.getpid(), ggen.open())
        return _session[1]


session().generate("krea2/image.generate", inputs={"prompt": "A white ceramic teapot.", "width": 1280, "height": 720})
```

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

With `runpod`, the session starts the server on a [Runpod](https://github.com/shiwano/ggen/blob/main/docs/providers/runpod.md) Pod with your `RUNPOD_API_KEY`, relays jobs to it, and stops it when the session closes:

```python
import ggen

with ggen.open(
    runpod=ggen.Runpod(gpu=["NVIDIA A40", "NVIDIA L40S"]),
    on_provision=lambda p: print(p.status, p.elapsed_ms),
) as g:
    g.generate("krea2/image.generate", inputs={"prompt": "A white ceramic teapot.", "width": 1280, "height": 720})
```

Sessions given the same `name` share a Pod, and the last one to close stops it. If the process is killed, the Pod stops once no one has used it for `unused_timeout` seconds (300 by default, at least 60). `ggen.instances()` lists the Pods ggen started, and `ggen.stop_instances()` stops those not in use, or every one with `force=True`.

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
