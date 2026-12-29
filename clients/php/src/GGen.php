<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Binary;
use GGen\Internal\Bundle;
use GGen\Internal\Job;
use GGen\Internal\Json;
use GGen\Internal\Moves;
use GGen\Internal\Paths;
use GGen\Internal\Session;

/**
 * Runs jobs in a `ggen session` child process. The process lives until `close`, or until the object is destroyed.
 *
 * @phpstan-import-type KindMap from Kinds
 * @phpstan-import-type Model from Kinds
 */
final class GGen
{
    /** The backend the session runs. */
    public readonly ?string $backend;
    private readonly Moves $moves;

    private function __construct(private readonly Session $session)
    {
        $this->backend = $session->backend;
        $this->moves = new Moves();
    }

    /**
     * Starts a session. With `url`, jobs are relayed to that `ggen serve` through the CPU binary,
     * Metal's on macOS arm64; with `runpod`, likewise to a `ggen serve` on a Runpod Pod it starts.
     *
     * @param string|list<string>|null                $modelDir      `--model-dir`; defaults to the binary's default
     * @param string|null                             $binaryDir     the binaries go to `<binaryDir>/<Version::SERVER>`;
     *                                                               defaults to `~/.cache/ggen/bin`
     * @param string|null                             $backend       `auto`, the default, runs the first of cuda, rocm, vulkan
     *                                                               and cpu that `GGen::devices()` lists; Metal on macOS arm64
     * @param int|null                                $device        the `index` of a device of the backend; defaults to 0
     * @param bool                                    $download      `false` downloads neither the binary nor weights; with
     *                                                               `url`, only the binary
     * @param string|null                             $engine        `fake` runs jobs without an engine or weights
     * @param string|null                             $hfToken       passed to the process, or with `runpod` to the Pod,
     *                                                               as `HF_TOKEN`
     * @param string|null                             $url           the `ggen serve` to relay jobs to
     * @param string|null                             $apiKey        the API key of `url`; with `runpod`, the `GGEN_API_KEY` of
     *                                                               the Pod's server, defaulting to a new Pod's random key,
     *                                                               or a reused Pod's own
     * @param (callable(DownloadProgress): void)|null $onDownload    called while the binary downloads
     * @param bool                                    $pruneBinaries `false` keeps the other versions' directories in
     *                                                               `binaryDir` after downloading a binary
     * @param string|null                             $civitaiToken  passed to the process, or with `runpod` to the Pod,
     *                                                               as `CIVITAI_TOKEN`
     * @param (callable(Provision): void)|null        $onProvision   with `runpod`, called until the Pod's server answers;
     *                                                               an exception it throws ends the session and is rethrown
     * @param int|null                                $outputTtl     the seconds a finished job and its unsaved outputs last;
     *                                                               defaults to 3600
     */
    public static function open(
        string|array|null $modelDir = null,
        ?string $binaryDir = null,
        ?string $backend = null,
        ?int $device = null,
        bool $download = true,
        ?string $engine = null,
        ?string $hfToken = null,
        ?string $url = null,
        ?string $apiKey = null,
        ?callable $onDownload = null,
        bool $pruneBinaries = true,
        ?string $civitaiToken = null,
        ?Runpod $runpod = null,
        ?callable $onProvision = null,
        ?int $outputTtl = null,
    ): self {
        $mode = $runpod !== null ? 'runpod' : ($url !== null ? 'url' : 'local');
        $options = [
            'url' => $url,
            'apiKey' => $apiKey,
            'modelDir' => $modelDir,
            'backend' => $backend,
            'device' => $device,
            'hfToken' => $hfToken,
            'civitaiToken' => $civitaiToken,
            'engine' => $engine,
            'onProvision' => $onProvision,
        ];
        $keys = [
            'local' => ['apiKey', 'onProvision'],
            'url' => ['modelDir', 'backend', 'device', 'hfToken', 'civitaiToken', 'engine', 'onProvision'],
            'runpod' => ['url', 'modelDir', 'backend', 'device', 'engine'],
        ][$mode];
        $misplaced = [];
        foreach ($keys as $key) {
            if ($options[$key] !== null) {
                $misplaced[] = $key;
            }
        }
        if ($misplaced !== []) {
            $where = ['local' => 'with url or runpod', 'url' => 'without url', 'runpod' => 'without runpod'][$mode];
            throw new GGenException('INPUT_INVALID', implode(', ', $misplaced) . ": only {$where}", $misplaced[0]);
        }
        if ($apiKey === '') {
            throw new GGenException('INPUT_INVALID', 'apiKey: empty', 'apiKey');
        }
        if ($runpod !== null) {
            self::checkRunpod($runpod);
        }
        $resolved = Binary::resolve($binaryDir, $mode === 'local' ? $backend : Binary::relayBackend(), $download, $onDownload, pruneBinaries: $pruneBinaries);
        $env = [];
        $outputArgs = $outputTtl === null ? [] : ["--output-ttl={$outputTtl}"];
        if ($runpod !== null) {
            if ($apiKey !== null) {
                $env['GGEN_API_KEY'] = $apiKey;
            }

            return new self(Session::start($resolved['path'], [...self::runpodArgs($runpod, $hfToken, $civitaiToken, $env), ...$outputArgs], $env, $onProvision, killOnInterrupt: false));
        }
        if ($url !== null) {
            $args = ['--url', $url];
            if ($apiKey !== null) {
                $env['GGEN_API_KEY'] = $apiKey;
            }
        } else {
            $args = self::localArgs($modelDir, $resolved['backend'], $device, $download, $engine, $hfToken, $civitaiToken, $env);
        }

        return new self(Session::start($resolved['path'], [...$args, ...$outputArgs], $env));
    }

    /**
     * Starts a `ggen serve` with the binary and the options of a local `open`. The process lives
     * until `close`, or until the object is destroyed.
     *
     * @param string|list<string>|null                $modelDir
     * @param string|null                             $host       `--host`: an IP address; defaults to `127.0.0.1`
     * @param int|null                                $port       `--port`; defaults to 0, a free port
     * @param string|null                             $apiKey     the bearer token every request must carry
     * @param (callable(DownloadProgress): void)|null $onDownload
     *
     * @throws GGenException `PROCESS_EXITED` with the process's stderr if it exits before it listens
     */
    public static function serve(
        string|array|null $modelDir = null,
        ?string $binaryDir = null,
        ?string $backend = null,
        ?int $device = null,
        bool $download = true,
        ?string $engine = null,
        ?string $hfToken = null,
        ?string $host = null,
        ?int $port = null,
        ?string $apiKey = null,
        ?callable $onDownload = null,
        bool $pruneBinaries = true,
        ?string $civitaiToken = null,
    ): GGenServer {
        if ($apiKey === '') {
            throw new GGenException('INPUT_INVALID', 'apiKey: empty', 'apiKey');
        }
        $resolved = Binary::resolve($binaryDir, $backend, $download, $onDownload, pruneBinaries: $pruneBinaries);
        $env = [];
        $args = self::localArgs($modelDir, $resolved['backend'], $device, $download, $engine, $hfToken, $civitaiToken, $env);
        if ($host !== null) {
            array_push($args, '--host', $host);
        }
        if ($port !== null) {
            array_push($args, '--port', (string) $port);
        }
        if ($apiKey !== null) {
            $env['GGEN_API_KEY'] = $apiKey;
        }

        return GGenServer::start($resolved['path'], $resolved['backend'], $args, $env);
    }

    /**
     * The instances that sessions started on GPU clouds, as `ggen instances list`.
     *
     * @param string|null                             $runpodApiKey defaults to the `RUNPOD_API_KEY` environment variable
     * @param (callable(DownloadProgress): void)|null $onDownload
     *
     * @return list<Instance>
     */
    public static function instances(?string $runpodApiKey = null, ?string $binaryDir = null, bool $download = true, ?callable $onDownload = null, bool $pruneBinaries = true): array
    {
        return self::instancesCommand(['list'], $runpodApiKey, $binaryDir, $download, $onDownload, $pruneBinaries);
    }

    /**
     * Stops the instances no session or job uses, or every one with `force`, as `ggen instances stop`,
     * and returns those it stopped.
     *
     * @param list<string>|null                       $names        the names to stop; defaults to every instance
     * @param bool                                    $force        stops instances with queued or running jobs too
     * @param string|null                             $runpodApiKey defaults to the `RUNPOD_API_KEY` environment variable
     * @param (callable(DownloadProgress): void)|null $onDownload
     *
     * @return list<Instance>
     */
    public static function stopInstances(
        ?array $names = null,
        bool $force = false,
        ?string $runpodApiKey = null,
        ?string $binaryDir = null,
        bool $download = true,
        ?callable $onDownload = null,
        bool $pruneBinaries = true,
    ): array {
        foreach ($names ?? [] as $name) {
            self::checkName($name, 'names');
        }
        $args = $force ? ['stop', '--force'] : ['stop'];

        return self::instancesCommand([...$args, '--', ...$names ?? []], $runpodApiKey, $binaryDir, $download, $onDownload, $pruneBinaries);
    }

    /**
     * The devices of the backends this machine can run, as `ggen devices`.
     *
     * @param (callable(DownloadProgress): void)|null $onDownload
     *
     * @return list<Device>
     */
    public static function devices(?string $binaryDir = null, bool $download = true, ?callable $onDownload = null, bool $pruneBinaries = true): array
    {
        return Binary::listDevices($binaryDir, $download, $onDownload, pruneBinaries: $pruneBinaries);
    }

    /**
     * Writes the binaries of `backends` for `platform` to `<binaryDir>/<Version::SERVER>` and the weights of `models`,
     * each a kind or `['kind' => ..., 'components' => ...]`, to `modelDir`, with the CPU binary of this machine, Metal's on macOS arm64.
     * `binaryDir` and `backends` are given together.
     *
     * @param list<Model>                             $models
     * @param string|null                             $platform   `linux-x86_64`, `linux-arm64`, `windows-x86_64` or `darwin-arm64`;
     *                                                            defaults to this machine's
     * @param list<string>                            $backends
     * @param string|list<string>|null                $modelDir   defaults to the binary's default, `~/.cache/ggen/models`
     * @param string|null                             $hfToken    passed to the process as `HF_TOKEN`
     * @param (callable(string, Progress): void)|null $onProgress receives the kind and each `Progress` of its fetch
     * @param bool                                    $verify     computes the SHA-256 of each weight already in `modelDir`
     *                                                            instead of trusting its record
     * @param string|null                             $civitaiToken passed to the process as `CIVITAI_TOKEN`
     *
     * @throws GGenException `CANCELLED` once `cancellation` is cancelled
     */
    public static function bundle(
        array $models = [],
        ?string $platform = null,
        array $backends = [],
        ?string $binaryDir = null,
        string|array|null $modelDir = null,
        ?string $hfToken = null,
        ?callable $onProgress = null,
        ?Cancellation $cancellation = null,
        bool $verify = false,
        ?string $civitaiToken = null,
    ): void {
        Bundle::run(['backend' => Binary::relayBackend()], $models, $platform, $backends, $binaryDir, $modelDir, $hfToken, $onProgress, $cancellation, $verify, $civitaiToken);
    }

    /**
     * Runs a job and waits for it. `inputs`, `params`, `formats` and `components` take the keys of
     * the request JSON; a media input is a file path. `onProgress` receives each `Progress` and
     * `onLog` each `LogRecord` while the job runs; an exception they throw cancels the job and is
     * rethrown once it ends. `id` is the job ID, a random UUID by default.
     *
     * @template K of key-of<KindMap>
     *
     * @param K                                                   $kind
     * @param array<string, mixed>&KindMap[K]['inputs']             $inputs
     * @param (array<string, mixed>&KindMap[K]['params'])|null      $params
     * @param (array<string, mixed>&KindMap[K]['formats'])|null     $formats
     * @param (array<string, mixed>&KindMap[K]['components'])|null  $components
     * @param (callable(Progress): void)|null                       $onProgress
     * @param (callable(LogRecord): void)|null                      $onLog
     *
     * @return (
     *     $formats is array{video?: string, frames: list<int>} ? Result&KindMap[K]['framesResult']
     *     : ($formats is array{images: string} ? Result&KindMap[K]['imagesResult']
     *     : ($formats is array{image: string} ? Result&KindMap[K]['imageResult']
     *     : ($formats is array{audio: string} ? Result&KindMap[K]['audioResult']
     *     : ($formats is array{raster: string} ? Result&KindMap[K]['rasterResult']
     *     : Result&KindMap[K]['result']))))
     * )
     *
     * @throws GGenException `CANCELLED` once `cancellation` is cancelled
     */
    public function run(
        string $kind,
        array $inputs,
        ?array $params = null,
        ?array $formats = null,
        ?array $components = null,
        ?string $id = null,
        ?callable $onProgress = null,
        ?callable $onLog = null,
        ?Cancellation $cancellation = null,
    ): Result {
        $request = [
            'kind' => $kind,
            'inputs' => Json::object(self::mediaRefs($kind, $inputs)),
            'params' => Json::object($params ?? []),
        ];
        if ($components !== null) {
            $request['components'] = Json::object($components);
        }
        if ($formats !== null) {
            $request['formats'] = Json::object($formats);
        }
        $done = $this->runJob($request, $id, $onProgress, $onLog, $cancellation);
        $outputs = [];
        foreach (\is_array($done['outputs'] ?? null) ? $done['outputs'] : [] as $output) {
            if (\is_array($output)) {
                $outputs[Json::string($output, 'name')] = $this->output($output);
            }
        }

        return new Result($outputs, \is_array($done['request'] ?? null) ? $done['request'] : []);
    }

    /**
     * Downloads the weights `kind` loads, the defaults with `components` in their place, without
     * running the model, and waits for it. `components` takes the keys of the request JSON.
     *
     * @template K of key-of<KindMap>
     *
     * @param K                                                  $kind
     * @param (array<string, mixed>&KindMap[K]['components'])|null $components
     * @param (callable(Progress): void)|null                      $onProgress
     * @param (callable(LogRecord): void)|null                     $onLog
     * @param bool                                                 $verify     computes the SHA-256 of each weight already in
     *                                                                         `modelDir` instead of trusting its record
     */
    public function fetch(
        string $kind,
        ?array $components = null,
        ?string $id = null,
        ?callable $onProgress = null,
        ?callable $onLog = null,
        ?Cancellation $cancellation = null,
        bool $verify = false,
    ): void {
        $model = ['kind' => $kind];
        if ($components !== null) {
            $model['components'] = Json::object($components);
        }
        $request = ['kind' => 'fetch', 'model' => $model];
        if ($verify) {
            $request['verify'] = true;
        }
        $this->runJob($request, $id, $onProgress, $onLog, $cancellation);
    }

    /**
     * The backend, the device that runs jobs, the devices with their free memory, and the loaded model.
     *
     * @return array<mixed>
     */
    public function health(): array
    {
        return $this->session->health();
    }

    /** The process ID of `ggen session`. */
    public function pid(): int
    {
        return $this->session->pid;
    }

    /** Ends the process; unsaved outputs are removed. */
    public function close(): void
    {
        $this->session->close();
    }

    public function isClosed(): bool
    {
        return $this->session->isClosed();
    }

    /**
     * @param array<string, mixed>             $request
     * @param (callable(Progress): void)|null  $onProgress
     * @param (callable(LogRecord): void)|null $onLog
     *
     * @return array<mixed>
     */
    private function runJob(array $request, ?string $id, ?callable $onProgress, ?callable $onLog, ?Cancellation $cancellation): array
    {
        if ($id === null || $id === '') {
            $id = Paths::uuid();
        }
        if (preg_match('//u', $id) !== 1) {
            throw new GGenException('INPUT_INVALID', 'id: not UTF-8', 'id');
        }
        if ($cancellation?->isCancelled() ?? false) {
            throw Job::cancelled($id);
        }
        $job = new Job($id, $onProgress, $onLog, $cancellation);
        $this->session->submit($job, $request);

        return $this->session->wait($job);
    }

    /**
     * @param list<string>                            $args
     * @param (callable(DownloadProgress): void)|null $onDownload
     *
     * @return list<Instance>
     */
    private static function instancesCommand(array $args, ?string $runpodApiKey, ?string $binaryDir, bool $download, ?callable $onDownload, bool $pruneBinaries): array
    {
        $resolved = Binary::resolve($binaryDir, Binary::relayBackend(), $download, $onDownload, pruneBinaries: $pruneBinaries);
        $env = $runpodApiKey === null ? [] : ['RUNPOD_API_KEY' => $runpodApiKey];
        $parsed = Json::decode(Binary::run($resolved['path'], ['instances', ...$args], env: $env));
        if ($parsed === null || !array_is_list($parsed)) {
            throw new GGenException('INTERNAL', 'ggen instances printed no list');
        }
        $instances = [];
        foreach ($parsed as $instance) {
            if (\is_array($instance)) {
                $instances[] = Instance::from($instance);
            }
        }

        return $instances;
    }

    private static function checkName(mixed $name, string $field): void
    {
        if (!\is_string($name) || preg_match('/^[a-z0-9-]{1,32}\z/', $name) !== 1) {
            throw new GGenException('INPUT_INVALID', "{$field}: expected 1 to 32 of a-z, 0-9 and -", $field);
        }
    }

    private static function checkRunpod(Runpod $runpod): void
    {
        $gpus = (array) $runpod->gpu;
        if ($gpus === [] || \in_array('', $gpus, true)) {
            throw new GGenException('INPUT_INVALID', 'runpod.gpu: expected GPU IDs', 'runpod.gpu');
        }
        if ($runpod->name !== null) {
            self::checkName($runpod->name, 'runpod.name');
        }
        foreach (['containerDisk' => 1, 'unusedTimeout' => 60] as $field => $least) {
            $value = $runpod->{$field};
            if ($value !== null && $value < $least) {
                throw new GGenException('INPUT_INVALID', "runpod.{$field}: expected an integer of at least {$least}", "runpod.{$field}");
            }
        }
    }

    /**
     * @param array<string, string> $env
     *
     * @return list<string>
     */
    private static function runpodArgs(Runpod $runpod, ?string $hfToken, ?string $civitaiToken, array &$env): array
    {
        $args = ['--runpod-name=' . ($runpod->name ?? bin2hex(random_bytes(8)))];
        foreach ((array) $runpod->gpu as $gpu) {
            $args[] = "--runpod-gpu={$gpu}";
        }
        if ($runpod->containerDisk !== null) {
            $args[] = "--runpod-container-disk={$runpod->containerDisk}";
        }
        if ($runpod->unusedTimeout !== null) {
            $args[] = "--runpod-unused-timeout={$runpod->unusedTimeout}";
        }
        if ($runpod->apiKey !== null) {
            $env['RUNPOD_API_KEY'] = $runpod->apiKey;
        }
        if ($hfToken !== null) {
            $env['HF_TOKEN'] = $hfToken;
        }
        if ($civitaiToken !== null) {
            $env['CIVITAI_TOKEN'] = $civitaiToken;
        }

        return $args;
    }

    /**
     * @param string|list<string>|null $modelDir
     * @param array<string, string>    $env
     *
     * @return list<string>
     */
    private static function localArgs(
        string|array|null $modelDir,
        string $backend,
        ?int $device,
        bool $download,
        ?string $engine,
        ?string $hfToken,
        ?string $civitaiToken,
        array &$env,
    ): array {
        $args = [];
        foreach ((array) $modelDir as $dir) {
            array_push($args, '--model-dir', $dir);
        }
        array_push($args, '--backend', $backend);
        if ($device !== null) {
            array_push($args, '--device', (string) $device);
        }
        if ($engine !== null) {
            array_push($args, '--engine', $engine);
        }
        if (!$download) {
            $args[] = '--offline';
        }
        if ($hfToken !== null) {
            $env['HF_TOKEN'] = $hfToken;
        }
        if ($civitaiToken !== null) {
            $env['CIVITAI_TOKEN'] = $civitaiToken;
        }

        return $args;
    }

    /** @param array<mixed> $output */
    private function output(array $output): Output|Images
    {
        return match ($output['type'] ?? null) {
            'image' => new Image($output, $this->moves),
            'images' => new Images($output, $this->moves),
            'audio' => new Audio($output, $this->moves),
            'video' => new Video($output, $this->moves),
            'transcript' => new Transcript($output, $this->moves),
            'beats' => new Beats($output, $this->moves),
            'raster' => new Raster($output, $this->moves),
            'intrinsics' => new Intrinsics($output, $this->moves),
            'embedding' => new Embedding($output, $this->moves),
            'detections' => new Detections($output, $this->moves),
            'shots' => new Shots($output, $this->moves),
            'tracks' => new Tracks($output, $this->moves),
            'poses' => new Poses($output, $this->moves),
            'faces' => new Faces($output, $this->moves),
            'caption' => new Caption($output, $this->moves),
            'classes' => new Classes($output, $this->moves),
            'trajectories' => new Trajectories($output, $this->moves),
            'cameras' => new Cameras($output, $this->moves),
            default => throw new GGenException('INTERNAL', 'an output of an unknown type ' . json_encode($output['type'] ?? null)),
        };
    }

    /**
     * @param array<string, mixed> $inputs
     *
     * @return array<string, mixed>
     */
    private static function mediaRefs(string $kind, array $inputs): array
    {
        foreach (Kinds::MEDIA_INPUTS[$kind] ?? [] as $key) {
            if (\array_key_exists($key, $inputs)) {
                $inputs[$key] = self::mediaRef($inputs[$key]);
            }
        }

        return $inputs;
    }

    private static function mediaRef(mixed $value): mixed
    {
        if (\is_string($value)) {
            return ['path' => Paths::absolute($value)];
        }
        if ($value instanceof \SplFileInfo) {
            return ['path' => Paths::absolute($value->getPathname())];
        }
        if (!\is_array($value)) {
            return $value;
        }
        if (array_is_list($value)) {
            return array_map(self::mediaRef(...), $value);
        }
        if (\is_string($value['path'] ?? null) && $value['path'] !== '') {
            $value['path'] = Paths::absolute($value['path']);
        }
        if (\array_key_exists('frames', $value)) {
            $value['frames'] = self::mediaRef($value['frames']);
        }
        if (isset($value['audio'])) {
            $value['audio'] = self::mediaRef($value['audio']);
        }

        return $value;
    }
}
