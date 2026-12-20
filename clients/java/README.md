# ggen

Image, video, and audio generation for Java. `GGen.open()` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```kotlin
implementation("io.github.shiwano:ggen:0.6.0")
```

It needs Java 21 or later.

```java
import io.github.shiwano.ggen.GGen;
import io.github.shiwano.ggen.Krea2ImageGenerate;

public class Teapot {
  public static void main(String[] args) throws Exception {
    try (GGen ggen = GGen.open()) {
      var result =
          ggen.generate(
              new Krea2ImageGenerate()
                  .inputs(
                      new Krea2ImageGenerate.Inputs()
                          .prompt("A white ceramic teapot on a blue linen cloth in afternoon light.")
                          .width(1280)
                          .height(720)));
      result.image().save("teapot.png");
    }
  }
}
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Linux arm64 (CUDA, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

A [provider](https://github.com/shiwano/ggen#rented-gpus)'s option starts the server on a rented GPU, relays the session to it, and stops it when the session closes.

```java
try (GGen ggen =
    GGen.open(
        new GGenOptions()
            .runpod(new GGenRunpodOptions().gpu("NVIDIA A40", "NVIDIA L40S"))
            .onProvision(p -> System.out.println(p.status() + " " + p.elapsedMs())))) {
  ggen.generate(
      new Krea2ImageGenerate()
          .inputs(new Krea2ImageGenerate.Inputs().prompt("A white ceramic teapot.")));
}
```

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
