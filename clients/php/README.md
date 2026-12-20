# shiwano/ggen

Image, video, and audio generation for PHP. `GGen::open()` downloads the [ggen](https://github.com/shiwano/ggen) binary for your platform on first use and runs it on the local GPU, and a generation downloads the weights it needs.

```sh
composer require shiwano/ggen
```

```php
use GGen\GGen;

$ggen = GGen::open();
$result = $ggen->generate('krea2/image.generate',
    inputs: ['prompt' => 'A white ceramic teapot on a blue linen cloth in afternoon light.', 'width' => 1280, 'height' => 720]);
$result['image']->save('teapot.png');
$ggen->close();
```

It runs on Linux x86_64 (CUDA, ROCm, Vulkan, CPU), Linux arm64 (CUDA, CPU), Windows x64 (CUDA, ROCm, Vulkan, CPU), and macOS arm64 (Metal), with PHP 8.3 or later and the `openssl` and `zlib` extensions.

`generate` blocks until the job ends. A `GGen\Cancellation` passed as `cancellation` cancels the job when its `cancel()` is called, from `onProgress` or a signal handler, and the job throws `GGen\GGenException` with the `errorCode` `CANCELLED`.

The process of `GGen::open()` ends with the object, so under PHP-FPM each request loads the model again. To keep the model loaded across requests, run one `ggen serve` beside PHP-FPM and pass its URL:

```sh
ggen serve --port 8080
```

`GGen::serve()`, from a PHP CLI script, starts the same server with the options of `GGen::open()` and the binary they resolve; `wait()` blocks until it exits:

```php
$server = GGen::serve(port: 8080);
$server->wait();
```

```php
$ggen = GGen::open(url: 'http://127.0.0.1:8080');
```

With `url`, `GGen::open()` relays jobs through the CPU binary, Metal on macOS, and downloads it on first use. Run once from the CLI as the PHP-FPM user at deploy time, it downloads the binary outside any request.

PHP-FPM clears the environment by default, so the binary and the weights go under the home of the PHP-FPM user. `env[XDG_CACHE_HOME]`, or `env[GGEN_BINARY_DIR]` and `env[GGEN_MODEL_DIR]`, in the pool configuration moves them.

The server must be the version `GGen\Version::SERVER` names. The binary the package downloads is at `~/.cache/ggen/bin/<version>/<platform>-<backend>/bin/ggen`.

The operations, progress, where the files go, and how to ship ggen with an app are in the [ggen README](https://github.com/shiwano/ggen#readme).

## On a rented GPU

A [provider](https://github.com/shiwano/ggen#rented-gpus)'s option starts the server on a rented GPU, relays the session to it, and stops it when the session closes.

```php
use GGen\GGen;
use GGen\Provision;
use GGen\Runpod;

$ggen = GGen::open(
    runpod: new Runpod(gpu: ['NVIDIA A40', 'NVIDIA L40S']),
    onProvision: fn(Provision $p) => print("{$p->status} {$p->elapsedMs}\n"),
);
```

## License

[MIT](https://github.com/shiwano/ggen/blob/main/LICENSE)
