# ggen

Image, video, and audio generation for C++. `ggen::GGen::open()` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

It is a CMake package for C++20 and CMake 3.21 or later:

```cmake
include(FetchContent)
FetchContent_Declare(ggen
  URL https://github.com/shiwano/ggen/archive/refs/tags/clients/cpp/v0.1.7.tar.gz
  SOURCE_SUBDIR clients/cpp)
FetchContent_MakeAvailable(ggen)

target_link_libraries(app PRIVATE ggen::ggen)
```

`cmake --install` installs it for `find_package(ggen)` instead.

```cpp
#include <ggen/ggen.hpp>

auto g = ggen::GGen::open();

auto result = g.generate("krea2/image.generate", {
    .inputs = {{"prompt", "A white ceramic teapot on a blue linen cloth in afternoon light."}, {"width", 1280}, {"height", 720}},
});
result.at("image").save("teapot.png");
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal). The binary is downloaded with the `curl` command, which Windows 10 1803 and later and macOS include. Minimal Linux images such as `debian:*-slim` and `alpine` lack it; install it there, or `open` fails with `BINARY_UNAVAILABLE`.

Requests and results are [nlohmann/json](https://github.com/nlohmann/json) values; the package includes its header, and `-DGGEN_VENDORED_JSON=OFF` uses `find_package(nlohmann_json)` instead. `generate` waits for the job; `submit` returns a `ggen::Job` with `result()` and `cancel()`. A stop request on `stop_token` cancels the job, and a cancelled job throws `ggen::GGenError` with the code `CANCELLED`.

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

`runpod` starts the server on a [Runpod](https://github.com/shiwano/ggen/blob/main/docs/providers/runpod.md) Pod with the `RUNPOD_API_KEY` environment variable or `api_key`, relays the session to it, and stops it when the session closes:

```cpp
ggen::Options options;
options.runpod = ggen::RunpodOptions{.gpu = {"NVIDIA A40", "NVIDIA L40S"}};
options.on_provision = [](const ggen::Provision& p) { std::cout << p.status << " " << p.elapsed_ms << "\n"; };
auto pod = ggen::GGen::open(std::move(options));
```

Sessions given the same `name` share a Pod, and the last one to close stops it. If the process is killed, the Pod stops once no one has used it for `unused_timeout` seconds (300 by default, at least 60). `ggen::GGen::instances()` lists the Pods ggen started, and `ggen::GGen::stop_instances()` stops those not in use, or every one with `force`.

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE). [nlohmann/json](third_party/nlohmann/LICENSE.MIT) is MIT.
