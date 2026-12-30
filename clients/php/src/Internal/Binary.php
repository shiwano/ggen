<?php

declare(strict_types=1);

namespace GGen\Internal;

use GGen\Cancellation;
use GGen\Device;
use GGen\DownloadProgress;
use GGen\GGenException;
use GGen\Version;

/**
 * Finds and downloads the `ggen` binary.
 *
 * @internal
 *
 * @phpstan-type Entry array{url: string, sha256: string, size: int|float}
 * @phpstan-type Manifest array{version: string, archives: array<string, Entry>, probes?: array<string, Entry>}
 */
final class Binary
{
    public const RELEASES = 'https://github.com/shiwano/ggen/releases/download';
    public const MANIFEST = 'manifest.json';
    public const ARCHIVE_DIGEST = '.archive-sha256';
    private const DOWNLOAD_INTERVAL_NS = 250_000_000;
    private const ABANDONED = 60 * 60;
    public const AUTO_ORDER = ['cuda', 'rocm', 'vulkan', 'cpu'];
    public const BACKENDS = ['cpu', 'cuda', 'rocm', 'vulkan', 'metal'];

    public static function platform(): string
    {
        $os = match (\PHP_OS_FAMILY) {
            'Linux' => 'linux',
            'Darwin' => 'darwin',
            'Windows' => 'windows',
            default => null,
        };
        $machine = strtolower(php_uname('m'));
        $arch = match (true) {
            \in_array($machine, ['x86_64', 'x64', 'amd64'], true) => 'x86_64',
            \in_array($machine, ['arm64', 'aarch64'], true) => 'arm64',
            default => null,
        };
        if ($os === null || $arch === null) {
            throw new GGenException('BINARY_UNAVAILABLE', 'unsupported platform ' . \PHP_OS_FAMILY . '-' . $machine);
        }

        return "{$os}-{$arch}";
    }

    /** A relay runs no engine; the binary is the platform's lightest. */
    public static function relayBackend(): string
    {
        return self::platform() === 'darwin-arm64' ? 'metal' : 'cpu';
    }

    public static function defaultBinaryDir(): string
    {
        return self::env('GGEN_BINARY_DIR') ?? Paths::join(self::env('XDG_CACHE_HOME') ?? Paths::join(self::home(), '.cache'), 'ggen', 'bin');
    }

    /** Removes the directories of the other versions in `root`, ignoring a failure to remove one. */
    public static function pruneVersions(string $root, string $version): void
    {
        foreach (is_dir($root) ? (@scandir($root) ?: []) : [] as $name) {
            $path = Paths::join($root, $name);
            if ($name !== $version && preg_match('/^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?\z/', $name) === 1 && is_dir($path) && !is_link($path)) {
                Paths::removeTree($path);
            }
        }
    }

    /** Removes the temporary directories of downloads to `binaryDir` that wrote nothing for an hour, ignoring a failure. */
    public static function removeAbandoned(string $binaryDir): void
    {
        clearstatcache();
        foreach (is_dir($binaryDir) ? (@scandir($binaryDir) ?: []) : [] as $name) {
            $path = Paths::join($binaryDir, $name);
            if (!str_starts_with($name, '.' . self::platform() . '-') || !is_dir($path) || is_link($path)) {
                continue;
            }
            $modified = @filemtime($path);
            if ($modified !== false && time() - max($modified, (int) @filemtime(Paths::join($path, 'archive.zip'))) > self::ABANDONED) {
                Paths::removeTree($path);
            }
        }
    }

    private static function env(string $name): ?string
    {
        $value = getenv($name);

        return $value === false || $value === '' ? null : $value;
    }

    private static function home(): string
    {
        $home = self::env('HOME') ?? (Paths::windows() ? self::env('USERPROFILE') : null);
        if ($home === null && \function_exists('posix_getpwuid') && \function_exists('posix_geteuid')) {
            $entry = posix_getpwuid(posix_geteuid());
            $home = \is_array($entry) && $entry['dir'] !== '' ? $entry['dir'] : null;
        }
        if ($home === null) {
            throw new GGenException('BINARY_UNAVAILABLE', 'the home directory is unknown; pass binaryDir');
        }

        return $home;
    }

    public static function executable(string $binaryDir, string $backend): string
    {
        return Paths::join($binaryDir, self::platform() . "-{$backend}", 'bin', Paths::windows() ? 'ggen.exe' : 'ggen');
    }

    /**
     * Returns the `ggen` executable and its backend, downloading it unless `download` is false.
     *
     * @param (callable(DownloadProgress): void)|null $onDownload
     * @param int|null                                $idleTimeout the milliseconds a download may receive nothing
     *
     * @return array{path: string, backend: string}
     */
    public static function resolve(
        ?string $binaryDir = null,
        ?string $backend = null,
        bool $download = true,
        ?callable $onDownload = null,
        ?string $releases = null,
        bool $pruneBinaries = true,
        ?int $idleTimeout = null,
    ): array {
        return HandlerFailure::unwrap(fn(): array => (new Resolver($binaryDir, $download, $onDownload, $releases, $pruneBinaries, $idleTimeout))->resolve($backend));
    }

    /**
     * `ggen devices`, run by the first binary in `binaryDir` that runs, the fallback's first,
     * else by `ggen-probe`, else, when the manifest has none for the platform,
     * by the downloaded fallback: Metal on macOS arm64, CPU elsewhere.
     *
     * @param (callable(DownloadProgress): void)|null $onDownload
     *
     * @return list<Device>
     */
    public static function listDevices(
        ?string $binaryDir = null,
        bool $download = true,
        ?callable $onDownload = null,
        ?string $releases = null,
        bool $pruneBinaries = true,
    ): array {
        $root = $binaryDir ?? self::defaultBinaryDir();
        $binaryDir = Paths::join($root, Version::SERVER);

        return HandlerFailure::unwrap(fn(): array => self::ioUnavailable($binaryDir, fn(): array => self::findDevices($root, $binaryDir, $download, $onDownload, $releases ?? self::RELEASES, $pruneBinaries)));
    }

    /**
     * Turns a failure to read or write `binaryDir` into `BINARY_UNAVAILABLE`.
     *
     * @template T
     *
     * @param callable(): T $body
     *
     * @return T
     */
    public static function ioUnavailable(string $binaryDir, callable $body): mixed
    {
        try {
            return $body();
        } catch (GGenException $e) {
            throw $e;
        } catch (\RuntimeException $e) {
            throw new GGenException('BINARY_UNAVAILABLE', "{$binaryDir}: {$e->getMessage()}", previous: $e);
        }
    }

    /**
     * @param (callable(DownloadProgress): void)|null $onDownload
     *
     * @return list<Device>
     */
    private static function findDevices(string $root, string $binaryDir, bool $download, ?callable $onDownload, string $releases, bool $pruneBinaries): array
    {
        $version = Version::SERVER;
        $fallback = self::relayBackend();
        $installed = array_values(array_filter(
            [$fallback, ...array_diff(self::BACKENDS, [$fallback])],
            static fn(string $b): bool => is_file(self::executable($binaryDir, $b)),
        ));
        /** @var list<\Throwable> $errors */
        $errors = [];
        foreach ($installed as $backend) {
            try {
                $resolved = self::resolve($root, $backend, false, null, $releases);

                return self::devices($resolved['path']);
            } catch (\Throwable $e) {
                $errors[] = $e;
            }
        }
        $tried = $installed;
        try {
            $source = self::savedManifest($binaryDir, $version);
        } catch (\Throwable) {
            $source = null;
        }
        if ($source === null && $download) {
            try {
                $source = self::releaseManifest($binaryDir, $version, $releases);
            } catch (\Throwable) {
                $source = null;
            }
        }
        $probe = $source['probes'][self::platform()] ?? null;
        if ($probe !== null && ($download || is_file(self::probePath($binaryDir, $probe)))) {
            $tried[] = 'ggen-probe';
            try {
                return self::probeDevices(self::ensureProbe($binaryDir, $probe));
            } catch (\Throwable $e) {
                $errors[] = $e;
            }
        }
        if ($probe === null && $download && !\in_array($fallback, $installed, true)) {
            $tried[] = $fallback;
            try {
                $resolved = (new Resolver($root, true, $onDownload, $releases, $pruneBinaries))->resolve($fallback);

                return self::devices($resolved['path']);
            } catch (HandlerFailure $e) {
                throw $e;
            } catch (\Throwable $e) {
                $errors[] = $e;
            }
        }
        if (\count($errors) === 1) {
            throw $errors[0];
        }
        if ($errors === []) {
            throw new GGenException('BINARY_UNAVAILABLE', 'no ggen binary for ' . self::platform() . " in {$binaryDir} and download is false");
        }
        $parts = [];
        foreach ($tried as $i => $name) {
            $parts[] = "{$name}: {$errors[$i]->getMessage()}";
        }
        $last = $errors[\count($errors) - 1];
        throw new GGenException($last instanceof GGenException ? $last->errorCode : 'BINARY_UNAVAILABLE', implode('; ', $parts));
    }

    /** @return Manifest */
    public static function parseManifest(string $text, string $origin): array
    {
        try {
            $manifest = json_decode($text, true, 512, \JSON_THROW_ON_ERROR);
        } catch (\JsonException $e) {
            throw new ManifestException("{$origin}: {$e->getMessage()}");
        }
        if (
            !\is_array($manifest) || !\is_string($manifest['version'] ?? null) || !\is_array($manifest['archives'] ?? null)
            || (isset($manifest['probes']) && !\is_array($manifest['probes']))
        ) {
            throw new ManifestException("{$origin}: not a manifest");
        }
        $entries = [...$manifest['archives'], ...($manifest['probes'] ?? [])];
        foreach ($entries as $key => $entry) {
            if (
                \is_array($entry) && \is_string($entry['sha256'] ?? null) && \is_string($entry['url'] ?? null)
                && preg_match('/^[0-9a-f]{64}$/i', $entry['sha256']) === 1
                && (\is_int($entry['size'] ?? null) || \is_float($entry['size'] ?? null)) && $entry['size'] > 0
                && preg_match('#^https?://#', $entry['url']) === 1
            ) {
                continue;
            }
            throw new ManifestException("{$origin}: invalid entry {$key}");
        }

        /** @var Manifest $manifest */
        return $manifest;
    }

    private static function readable(string $text): bool
    {
        try {
            self::parseManifest($text, self::MANIFEST);

            return true;
        } catch (ManifestException) {
            return false;
        }
    }

    public static function readText(string $path): ?string
    {
        if (!is_file($path)) {
            return null;
        }
        $text = @file_get_contents($path);

        return $text === false ? null : $text;
    }

    /**
     * `<binaryDir>/manifest.json`, unless it is absent or unreadable; one of another version is refused.
     *
     * @return Manifest|null
     */
    public static function savedManifest(string $binaryDir, string $version): ?array
    {
        $path = Paths::join($binaryDir, self::MANIFEST);
        $text = self::readText($path);
        if ($text === null || !self::readable($text)) {
            return null;
        }
        $manifest = self::parseManifest($text, $path);
        if ($manifest['version'] !== $version) {
            throw new GGenException('BINARY_UNAVAILABLE', "{$binaryDir} holds the binaries of ggen {$manifest['version']}, not {$version}; use another binaryDir");
        }

        return $manifest;
    }

    /**
     * The manifest of the release of `version`, saved as `<binaryDir>/manifest.json` when none is there.
     *
     * @return Manifest
     */
    public static function releaseManifest(string $binaryDir, string $version, string $releases): array
    {
        $url = "{$releases}/v{$version}/" . self::MANIFEST;
        try {
            $text = Http::get($url);
            $manifest = self::parseManifest($text, $url);
            if ($manifest['version'] !== $version) {
                throw new ManifestException("version {$manifest['version']}, expected {$version}");
            }
        } catch (\RuntimeException $e) {
            throw new GGenException('BINARY_UNAVAILABLE', "{$url}: {$e->getMessage()}", previous: $e);
        }
        self::save($binaryDir, $text);
        self::savedManifest($binaryDir, $version);

        return $manifest;
    }

    /** Writes `text` as `<binaryDir>/manifest.json` unless a readable one is there. */
    private static function save(string $binaryDir, string $text): void
    {
        $path = Paths::join($binaryDir, self::MANIFEST);
        $current = self::readText($path);
        if ($current !== null && self::readable($current)) {
            return;
        }
        Paths::mkdir($binaryDir);
        $temp = Paths::join($binaryDir, '.' . self::MANIFEST . '.' . Paths::uuid());
        if (@file_put_contents($temp, $text) === false || !@rename($temp, $path)) {
            @unlink($temp);
            throw new \RuntimeException("{$path}: " . Paths::lastError('cannot write the manifest'));
        }
    }

    public static function checkVersion(string $binary, string $version): void
    {
        $words = preg_split('/\s+/', trim(self::run($binary, ['--version']))) ?: [];
        $actual = (string) end($words);
        if ($actual !== $version) {
            throw new GGenException('BINARY_UNAVAILABLE', "{$binary} is ggen {$actual}, not {$version}; use another binaryDir");
        }
    }

    /**
     * `ggen bundle`, run by the binary `resolve` finds with `runner`, with the release manifest of this version.
     *
     * @param array{binaryDir?: string|null, backend: string, releases?: string|null} $runner
     * @param list<string>                                                           $backends
     */
    public static function placeBinaries(array $runner, string $platform, array $backends, string $binaryDir, ?Cancellation $cancellation): void
    {
        $releases = $runner['releases'] ?? null;
        $args = ['bundle', '--binary-dir', $binaryDir, '--platform', $platform];
        foreach ($backends as $backend) {
            array_push($args, '--backend', $backend);
        }
        array_push($args, '--manifest', ($releases ?? self::RELEASES) . '/v' . Version::SERVER . '/' . self::MANIFEST);
        $resolved = self::resolve($runner['binaryDir'] ?? null, $runner['backend'], true, null, $releases);
        try {
            self::run($resolved['path'], $args, $cancellation);
        } catch (GGenException $e) {
            if ($e->errorCode !== 'PROCESS_EXITED' || $e->stderr === null) {
                throw $e;
            }
            $lines = preg_split('/\r?\n/', trim($e->stderr)) ?: [];
            $last = trim($e->stderr) === '' ? $e->getMessage() : (string) preg_replace('/^Error: /', '', (string) end($lines));
            throw new GGenException('BINARY_UNAVAILABLE', $last, stderr: $e->stderr, previous: $e);
        }
    }

    /**
     * The environment of this process without `GGEN_API_KEY`, with `env` over it.
     *
     * @param array<string, string> $env
     *
     * @return array<string, string>
     */
    public static function environment(array $env): array
    {
        return [...array_filter(getenv(), static fn(string $name): bool => strtoupper($name) !== 'GGEN_API_KEY', ARRAY_FILTER_USE_KEY), ...$env];
    }

    /**
     * Runs `binary` with `args` and returns its stdout. Once `cancellation` is cancelled, the process
     * is killed and `CANCELLED` is thrown. With `env`, the process gets `environment(env)`, and the
     * error it prints to stdout as `{"error": ...}` when it fails is thrown.
     *
     * @param list<string>               $args
     * @param array<string, string>|null $env
     */
    public static function run(string $binary, array $args, ?Cancellation $cancellation = null, ?array $env = null): string
    {
        $command = implode(' ', [$binary, ...$args]);
        $stdout = tempnam(sys_get_temp_dir(), 'ggen-out-');
        $stderr = tempnam(sys_get_temp_dir(), 'ggen-err-');
        try {
            if ($stdout === false || $stderr === false) {
                throw new GGenException('PROCESS_EXITED', "{$command}: " . Paths::lastError('cannot create a temporary file'));
            }
            $process = @proc_open(
                [$binary, ...$args],
                [0 => ['pipe', 'r'], 1 => ['file', $stdout, 'w'], 2 => ['file', $stderr, 'w']],
                $pipes,
                null,
                $env === null ? null : self::environment($env),
                ['bypass_shell' => true],
            );
            if (!\is_resource($process)) {
                throw new GGenException('PROCESS_EXITED', "{$command}: " . Paths::lastError('cannot start the process'));
            }
            fclose($pipes[0]);
            $status = $cancellation === null ? proc_close($process) : self::wait($process, $command, $cancellation);
            if ($status !== 0) {
                $tail = substr((string) @file_get_contents($stderr), -8192);
                $printed = $env === null ? null : Json::decode((string) @file_get_contents($stdout));
                if (\is_array($printed['error'] ?? null)) {
                    throw GGenException::fromDetail($printed['error'], stderr: $tail);
                }
                throw new GGenException('PROCESS_EXITED', "{$command} exited with {$status}", stderr: $tail);
            }

            return (string) @file_get_contents($stdout);
        } finally {
            foreach ([$stdout, $stderr] as $file) {
                if ($file !== false) {
                    @unlink($file);
                }
            }
        }
    }

    /** @param resource $process */
    private static function wait($process, string $command, Cancellation $cancellation): int
    {
        while (true) {
            $state = proc_get_status($process);
            if (!$state['running']) {
                proc_close($process);

                return $state['signaled'] ? 128 + $state['termsig'] : $state['exitcode'];
            }
            if ($cancellation->isCancelled()) {
                proc_terminate($process, 9);
                proc_close($process);
                throw new GGenException('CANCELLED', "{$command} was cancelled");
            }
            usleep(20_000);
        }
    }

    /** @return list<Device> */
    public static function devices(string $binary): array
    {
        return self::parseDevices(self::run($binary, ['devices']));
    }

    /** @return list<Device> */
    public static function probeDevices(string $probe): array
    {
        return self::parseDevices(self::run($probe, []));
    }

    /** @return list<Device> */
    private static function parseDevices(string $text): array
    {
        $parsed = Json::decode($text);
        if ($parsed === null || !\is_array($parsed['devices'] ?? null)) {
            throw new \RuntimeException('the device list is not JSON');
        }
        $devices = [];
        foreach ($parsed['devices'] as $device) {
            if (!\is_array($device)) {
                continue;
            }
            $devices[] = new Device(
                Json::string($device, 'backend'),
                Json::int($device, 'index') ?? 0,
                Json::string($device, 'name'),
                Json::int($device, 'memoryTotal'),
            );
        }

        return $devices;
    }

    /** @param Entry $entry */
    public static function probePath(string $binaryDir, array $entry): string
    {
        return Paths::join($binaryDir, self::platform() . '-probe', strtolower($entry['sha256']) . (Paths::windows() ? '.exe' : ''));
    }

    /**
     * Downloads `ggen-probe` unless it is there.
     *
     * @param Entry $entry
     */
    public static function ensureProbe(string $binaryDir, array $entry): string
    {
        $path = self::probePath($binaryDir, $entry);
        if (is_file($path)) {
            return $path;
        }
        $dir = \dirname($path);
        Paths::mkdir($dir);
        $temp = Paths::join($dir, '.' . Paths::uuid());
        try {
            self::unavailable($entry, static fn() => self::fetchArchive($entry, $temp, null));
            if (!Paths::windows()) {
                chmod($temp, 0o755);
            }
            if (!@rename($temp, $path) && !is_file($path)) {
                throw new \RuntimeException("{$path}: " . Paths::lastError('cannot place the probe'));
            }
        } finally {
            @unlink($temp);
        }

        return $path;
    }

    /**
     * @param Manifest                                $source
     * @param (callable(DownloadProgress): void)|null $onDownload
     */
    public static function install(array $source, string $binaryDir, string $backend, ?callable $onDownload, ?int $idleTimeout = null): void
    {
        $key = self::platform() . "-{$backend}";
        $entry = $source['archives'][$key] ?? null;
        if ($entry === null) {
            throw new GGenException('BINARY_UNAVAILABLE', "no archive for {$key} in the manifest of {$source['version']}");
        }
        $dest = Paths::join($binaryDir, $key);
        Paths::mkdir($binaryDir);
        $temp = Paths::join($binaryDir, ".{$key}-" . Paths::uuid());
        Paths::mkdir($temp);
        try {
            $archive = Paths::join($temp, 'archive.zip');
            $total = (int) $entry['size'];
            self::unavailable($entry, static function () use ($entry, $archive, $temp, $key, $backend, $total, $onDownload, $idleTimeout): void {
                self::fetchArchive($entry, $archive, $onDownload === null ? null : static function (int $completed) use ($onDownload, $backend, $total): void {
                    try {
                        $onDownload(new DownloadProgress($backend, $completed, $total));
                    } catch (\Throwable $e) {
                        throw new HandlerFailure($e);
                    }
                }, $idleTimeout);
                Zip::extract($archive, Paths::join($temp, $key));
            });
            if (!is_file(self::executable($temp, $backend))) {
                throw new GGenException('BINARY_UNAVAILABLE', "{$entry['url']}: no ggen executable in the archive");
            }
            if (!Paths::windows()) {
                chmod(self::executable($temp, $backend), 0o755);
            }
            $digest = Paths::join($temp, $key, self::ARCHIVE_DIGEST);
            if (file_put_contents($digest, "{$entry['sha256']}\n") === false) {
                throw new GGenException('BINARY_UNAVAILABLE', "{$digest}: " . Paths::lastError('cannot write the file'));
            }
            self::place(Paths::join($temp, $key), $dest, $binaryDir, $backend, $entry);
        } finally {
            Paths::removeTree($temp);
        }
    }

    /** @param Entry $entry */
    private static function place(string $extracted, string $dest, string $binaryDir, string $backend, array $entry): void
    {
        if (!is_dir($dest) && @rename($extracted, $dest)) {
            return;
        }
        $reason = Paths::lastError('it exists');
        if (!is_file(self::executable($binaryDir, $backend))) {
            throw new GGenException('BINARY_UNAVAILABLE', "{$dest} exists without the ggen executable; remove it ({$reason})");
        }
        $recorded = trim((string) self::readText(Paths::join($dest, self::ARCHIVE_DIGEST)));
        if (strtolower($recorded) !== strtolower($entry['sha256'])) {
            throw new GGenException('BINARY_UNAVAILABLE', "{$dest} holds another archive than {$entry['url']}; remove it");
        }
    }

    /**
     * @param Entry           $entry
     * @param callable(): void $body
     */
    private static function unavailable(array $entry, callable $body): void
    {
        try {
            $body();
        } catch (GGenException $e) {
            throw $e;
        } catch (\RuntimeException $e) {
            throw new GGenException('BINARY_UNAVAILABLE', "{$entry['url']}: {$e->getMessage()}", previous: $e);
        }
    }

    /**
     * @param Entry                       $entry
     * @param (callable(int): void)|null $onProgress
     */
    private static function fetchArchive(array $entry, string $path, ?callable $onProgress, ?int $idleTimeout = null): void
    {
        $file = @fopen($path, 'wb');
        if ($file === false) {
            throw new \RuntimeException("{$path}: " . Paths::lastError('cannot create the file'));
        }
        $digest = hash_init('sha256');
        $completed = 0;
        $reported = null;
        $reportedBytes = 0;
        try {
            Http::stream($entry['url'], static function (string $chunk) use ($file, $digest, &$completed, &$reported, &$reportedBytes, $onProgress): void {
                hash_update($digest, $chunk);
                if (fwrite($file, $chunk) !== \strlen($chunk)) {
                    throw new \RuntimeException(Paths::lastError('cannot write the archive'));
                }
                $completed += \strlen($chunk);
                $now = hrtime(true);
                if ($onProgress !== null && ($reported === null || $now - $reported >= self::DOWNLOAD_INTERVAL_NS)) {
                    $reported = $now;
                    $reportedBytes = $completed;
                    $onProgress($completed);
                }
            }, $idleTimeout);
            if ($onProgress !== null && $reportedBytes !== $completed) {
                $onProgress($completed);
            }
        } finally {
            fclose($file);
        }
        $actual = hash_final($digest);
        if ($actual !== strtolower($entry['sha256'])) {
            throw new GGenException('BINARY_UNAVAILABLE', "{$entry['url']}: SHA-256 {$actual} does not match {$entry['sha256']}");
        }
    }
}
