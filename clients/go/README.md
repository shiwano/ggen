# ggen

Image, video, and audio generation for Go. `ggen.Open` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```sh
go get github.com/shiwano/ggen/clients/go
```

It needs Go 1.27 or later.

```go
package main

import (
	"context"
	"log"

	ggen "github.com/shiwano/ggen/clients/go"
)

func main() {
	ctx := context.Background()
	g, err := ggen.Open(ctx)
	if err != nil {
		log.Fatal(err)
	}
	defer g.Close()

	result, err := g.Generate(ctx, ggen.Krea2ImageGenerate{
		Inputs: ggen.Krea2ImageGenerateInputs{
			Prompt: "A white ceramic teapot on a blue linen cloth in afternoon light.",
			Width:  1280,
			Height: 720,
		},
	})
	if err != nil {
		log.Fatal(err)
	}
	if err := result.Image.Save("teapot.png"); err != nil {
		log.Fatal(err)
	}
}
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

`ggen.WithRunpod` starts the server on a [Runpod](https://github.com/shiwano/ggen/blob/main/docs/providers/runpod.md) Pod with the API key in `RUNPOD_API_KEY`, relays the session to it, and stops it when the session closes:

```go
package main

import (
	"context"
	"log"

	ggen "github.com/shiwano/ggen/clients/go"
)

func main() {
	ctx := context.Background()
	g, err := ggen.Open(ctx,
		ggen.WithRunpod(ggen.Runpod{GPU: []string{"NVIDIA A40", "NVIDIA L40S"}}),
		ggen.WithProvision(func(p ggen.Provision) { log.Println(p.Status, p.ElapsedMs) }),
	)
	if err != nil {
		log.Fatal(err)
	}
	defer g.Close()
}
```

Sessions given the same `Name` share a Pod, and the last one to close stops it. If the process is killed, the Pod stops once no one has used it for `UnusedTimeout` seconds (300 by default, at least 60). `ggen.Instances` lists the Pods ggen started, and `ggen.StopInstances` stops those not in use, or every one with `force`.

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
