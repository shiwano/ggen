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

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
