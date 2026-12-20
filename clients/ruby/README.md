# ggen

Image, video, and audio generation for Ruby. `GGen.open` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```sh
gem install ggen
```

```ruby
require "ggen"

GGen.open do |ggen|
  result = ggen.generate("krea2/image.generate",
    inputs: { prompt: "A white ceramic teapot on a blue linen cloth in afternoon light.", width: 1280, height: 720 })
  result[:image].save("teapot.png")
end
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Linux arm64 (CUDA, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal).

A session belongs to the process that opened it; in a forked child it raises `GGen::Error` with the code `PROCESS_EXITED`. Under a server that forks workers, such as Puma in cluster mode, open one in each worker:

```ruby
module Generator
  LOCK = Mutex.new

  def self.ggen
    LOCK.synchronize do
      @ggen = nil unless @pid == Process.pid
      @pid = Process.pid
      @ggen ||= GGen.open
    end
  end
end

Generator.ggen.generate("krea2/image.generate", inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 })
```

The operations, progress and cancellation, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

A [provider](https://github.com/shiwano/ggen#rented-gpus)'s option starts the server on a rented GPU, relays the session to it, and stops it when the session closes.

```ruby
GGen.open(runpod: { gpu: ["NVIDIA A40", "NVIDIA L40S"] },
          on_provision: ->(provision) { puts provision.status, provision.elapsed_ms }) do |ggen|
  ggen.generate("krea2/image.generate", inputs: { prompt: "A white ceramic teapot.", width: 1280, height: 720 })
end
```

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
