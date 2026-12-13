# ggen

Image, video, and audio generation for Java. `GGen.open()` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```kotlin
implementation("io.github.shiwano:ggen:0.1.7")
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

## On a rented GPU

`runpod` starts the server on a [Runpod](https://github.com/shiwano/ggen/blob/main/docs/providers/runpod.md) Pod with your `RUNPOD_API_KEY`, relays the session to it, and stops it when the session closes.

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

Sessions given the same `name` share a Pod, and the last one to close stops it. If the process is killed, the Pod stops once no one has used it for `unusedTimeout` seconds (300 by default, at least 60). `GGen.instances()` lists the Pods ggen started, and `GGen.stopInstances(names, force)` stops those of `names`, every one when it is empty, not in use, or each of them with `force`.

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
