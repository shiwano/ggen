# ggen

Image, video, and audio generation for Java. `GGen.open()` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```kotlin
implementation("io.github.shiwano:ggen:0.1.6")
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

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
