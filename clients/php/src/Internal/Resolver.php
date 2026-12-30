<?php

declare(strict_types=1);

namespace GGen\Internal;

use GGen\Device;
use GGen\DownloadProgress;
use GGen\GGenException;
use GGen\Version;

/**
 * Chooses the backend and makes its binary ready, for one call.
 *
 * @internal
 *
 * @phpstan-import-type Manifest from Binary
 * @phpstan-import-type Entry from Binary
 *
 * @phpstan-type Lister array{string, callable(): list<Device>}
 * @phpstan-type Failure array{string, \Throwable}
 * @phpstan-type Source array{manifest: Manifest|null, consulted: bool, unreachable: string}
 */
final class Resolver
{
    private readonly string $version;
    private readonly string $root;
    private readonly string $binaryDir;
    private readonly string $releases;
    private readonly string $platform;
    /** @var (callable(DownloadProgress): void)|null */
    private $onDownload;
    /** @var Manifest|null */
    private ?array $merged = null;

    /** @param (callable(DownloadProgress): void)|null $onDownload */
    public function __construct(?string $binaryDir, private readonly bool $download, ?callable $onDownload, ?string $releases, private readonly bool $pruneBinaries = true, private readonly ?int $idleTimeout = null)
    {
        $this->version = Version::SERVER;
        $this->root = $binaryDir ?? Binary::defaultBinaryDir();
        $this->binaryDir = Paths::join($this->root, $this->version);
        $this->onDownload = $onDownload;
        $this->releases = $releases ?? Binary::RELEASES;
        $this->platform = Binary::platform();
    }

    /** @return array{path: string, backend: string} */
    public function resolve(?string $backend): array
    {
        return Binary::ioUnavailable($this->binaryDir, fn(): array => $this->choose($backend));
    }

    /**
     * The devices that the first binary in `binaryDir` that runs lists, the fallback's first, else what
     * `downloadedListers` give.
     *
     * @return list<Device>
     */
    public function devices(): array
    {
        return Binary::ioUnavailable($this->binaryDir, function (): array {
            $fallback = Binary::relayBackend();
            $installed = $this->installed([$fallback, ...array_diff(Binary::BACKENDS, [$fallback])]);
            $failures = [];
            $found = self::firstDevices(array_map(fn(string $b): array => $this->resolvedLister($b, false), $installed), $failures)
                ?? self::firstDevices($this->downloadedListers($fallback, $installed), $failures);
            if ($found !== null) {
                return $found[1];
            }
            if ($failures === []) {
                throw new GGenException('BINARY_UNAVAILABLE', "no ggen binary for {$this->platform} in {$this->binaryDir} and download is false");
            }
            $last = $failures[\count($failures) - 1][1];
            if (\count($failures) === 1) {
                throw $last;
            }
            throw new GGenException($last instanceof GGenException ? $last->errorCode : 'BINARY_UNAVAILABLE', self::describe($failures));
        });
    }

    /** @return array{path: string, backend: string} */
    private function choose(?string $backend): array
    {
        if ($this->download) {
            Binary::removeAbandoned($this->binaryDir);
        }
        if ($backend === null || $backend === 'auto') {
            try {
                $chosen = $this->detect(false);
            } catch (\Throwable $e) {
                if (!$this->download || $e instanceof HandlerFailure) {
                    throw $e;
                }
                $chosen = $this->detect(true);
            }
            if ($chosen['missing']) {
                $this->merged();
                $chosen = $this->detect(true);
            }
            $backend = $chosen['backend'];
        } elseif (!\in_array($backend, Binary::BACKENDS, true)) {
            throw new GGenException('INPUT_INVALID', 'backend: one of auto, ' . implode(', ', Binary::BACKENDS), 'backend');
        }

        return ['path' => $this->ensureBackend($backend), 'backend' => $backend];
    }

    /** @return Manifest|null */
    private function known(): ?array
    {
        return Binary::savedManifest($this->binaryDir, $this->version);
    }

    /** @return Manifest */
    private function merged(): array
    {
        if ($this->merged === null) {
            $release = Binary::releaseManifest($this->binaryDir, $this->version, $this->releases);
            $saved = $this->known();
            $this->merged = [
                'version' => $this->version,
                'archives' => [...$release['archives'], ...($saved['archives'] ?? [])],
                'probes' => [...($release['probes'] ?? []), ...($saved['probes'] ?? [])],
            ];
        }

        return $this->merged;
    }

    private function ensureBackend(string $backend): string
    {
        $path = Binary::executable($this->binaryDir, $backend);
        $key = "{$this->platform}-{$backend}";
        if (is_file($path)) {
            $expected = $this->known()['archives'][$key]['sha256'] ?? null;
            $recorded = Binary::readText(Paths::join($this->binaryDir, $key, Binary::ARCHIVE_DIGEST));
            if ($expected === null || $recorded === null) {
                Binary::checkVersion($path, $this->version);
            } elseif (strtolower(trim($recorded)) !== strtolower($expected)) {
                throw new GGenException('BINARY_UNAVAILABLE', Paths::join($this->binaryDir, $key) . " holds another archive than the manifest of {$this->version}; remove it");
            }

            return $path;
        }
        if (!$this->download) {
            throw new GGenException('BINARY_UNAVAILABLE', "{$path} not found and download is false");
        }
        $local = $this->known();
        $source = $local !== null && isset($local['archives'][$key]) ? $local : $this->merged();
        Binary::install($source, $this->binaryDir, $backend, $this->onDownload, $this->idleTimeout);
        if ($this->pruneBinaries) {
            Binary::pruneVersions($this->root, $this->version);
        }

        return $path;
    }

    /**
     * Those of `backends` whose executable is in `binaryDir`.
     *
     * @param list<string> $backends
     *
     * @return list<string>
     */
    private function installed(array $backends): array
    {
        return array_values(array_filter($backends, fn(string $b): bool => is_file(Binary::executable($this->binaryDir, $b))));
    }

    /**
     * The first backend of `AUTO_ORDER` with a binary whose devices are here, and whether the devices
     * report a better one that only the release's manifest may have; `remote` asks the release first.
     *
     * @return array{backend: string, missing: bool}
     */
    private function detect(bool $remote): array
    {
        if ($this->platform === 'darwin-arm64') {
            return ['backend' => 'metal', 'missing' => false];
        }
        $installed = $this->installed(Binary::AUTO_ORDER);
        $source = $this->source($remote, $installed);
        $candidates = $this->candidates($source, $installed);
        $settled = $source['consulted'] || !$this->download;
        if ($settled && $candidates === ['cpu']) {
            return ['backend' => 'cpu', 'missing' => false];
        }
        $failures = [];
        $found = self::firstDevices($this->listers($candidates, $installed, $source['manifest']), $failures);
        if ($found !== null) {
            [$name, $devices] = $found;
            $available = array_map(static fn(Device $d): string => $d->backend, $devices);
            $reported = array_values(array_intersect(Binary::AUTO_ORDER, $available));
            $usable = array_values(array_intersect($candidates, $available));
            if ($usable !== []) {
                return ['backend' => $usable[0], 'missing' => !$settled && $reported[0] !== $usable[0]];
            }
            $failures[] = [$name, new \RuntimeException('none of ' . implode(', ', $candidates) . ' has a device')];
        }
        throw new GGenException('BINARY_UNAVAILABLE', "no ggen backend for {$this->platform} runs here (" . self::describe($failures) . ')');
    }

    /**
     * The manifest `auto` chooses with, whether the release was asked for it, and why it is missing then.
     *
     * @param list<string> $installed
     *
     * @return Source
     */
    private function source(bool $remote, array $installed): array
    {
        $source = ['manifest' => null, 'consulted' => false, 'unreachable' => ''];
        if (!$this->download) {
            return $source;
        }
        $saved = $this->known();
        if (!$remote && ($saved !== null || $installed !== [])) {
            return ['manifest' => $saved] + $source;
        }
        try {
            return ['manifest' => $this->merged(), 'consulted' => true] + $source;
        } catch (\Throwable $e) {
            return ['consulted' => true, 'unreachable' => " ({$e->getMessage()})"] + $source;
        }
    }

    /**
     * The backends that are installed or have an archive, in the order of `AUTO_ORDER`.
     *
     * @param Source       $source
     * @param list<string> $installed
     *
     * @return non-empty-list<string>
     */
    private function candidates(array $source, array $installed): array
    {
        $archives = $source['manifest']['archives'] ?? [];
        $candidates = array_values(array_filter(
            Binary::AUTO_ORDER,
            fn(string $b): bool => \in_array($b, $installed, true) || isset($archives["{$this->platform}-{$b}"]),
        ));
        if ($candidates === []) {
            $where = $this->download ? "{$this->binaryDir} or the manifest of {$this->version}" : $this->binaryDir;
            throw new GGenException('BINARY_UNAVAILABLE', "no ggen binary for {$this->platform} in {$where}{$source['unreachable']}");
        }

        return $candidates;
    }

    /**
     * The candidates' binaries, cpu's first, then the installed ones; `ggen-probe` stands in for those
     * not installed.
     *
     * @param list<string>  $candidates
     * @param list<string>  $installed
     * @param Manifest|null $manifest
     *
     * @return list<Lister>
     */
    private function listers(array $candidates, array $installed, ?array $manifest): array
    {
        $present = array_intersect($candidates, $installed);
        $order = array_values(array_unique([...array_intersect($candidates, ['cpu']), ...$present, ...$candidates]));
        $lister = fn(string $b): array => [$b, fn(): array => Binary::devices($this->ensureBackend($b))];
        $probe = $manifest['probes'][$this->platform] ?? null;
        if ($probe === null) {
            return array_map($lister, $order);
        }
        $listers = array_map($lister, array_values(array_intersect($order, $installed)));

        return \count($listers) < \count($order) ? [...$listers, $this->probeLister($probe)] : $listers;
    }

    /**
     * What lists the devices when no installed binary does.
     *
     * @param list<string> $installed
     *
     * @return list<Lister>
     */
    private function downloadedListers(string $fallback, array $installed): array
    {
        $probe = $this->listingManifest()['probes'][$this->platform] ?? null;
        if ($probe !== null) {
            $usable = $this->download || is_file(Binary::probePath($this->binaryDir, $probe));

            return $usable ? [$this->probeLister($probe)] : [];
        }

        return $this->download && !\in_array($fallback, $installed, true) ? [$this->resolvedLister($fallback, true)] : [];
    }

    /** @return Manifest|null */
    private function listingManifest(): ?array
    {
        try {
            $saved = $this->known();
        } catch (\Throwable) {
            $saved = null;
        }
        if ($saved !== null || !$this->download) {
            return $saved;
        }
        try {
            return Binary::releaseManifest($this->binaryDir, $this->version, $this->releases);
        } catch (\Throwable) {
            return null;
        }
    }

    /** @return Lister */
    private function resolvedLister(string $backend, bool $download): array
    {
        return [$backend, fn(): array => Binary::devices((new self($this->root, $download, $this->onDownload, $this->releases, $this->pruneBinaries, $this->idleTimeout))->resolve($backend)['path'])];
    }

    /**
     * @param Entry $probe
     *
     * @return Lister
     */
    private function probeLister(array $probe): array
    {
        return ['ggen-probe', fn(): array => Binary::probeDevices(Binary::ensureProbe($this->binaryDir, $probe))];
    }

    /**
     * The name and the devices of the first of `listers` that runs; `failures` gets those before it.
     *
     * @param list<Lister>  $listers
     * @param list<Failure> $failures
     *
     * @param-out list<Failure> $failures
     *
     * @return array{string, list<Device>}|null
     */
    private static function firstDevices(array $listers, array &$failures): ?array
    {
        foreach ($listers as [$name, $list]) {
            try {
                return [$name, $list()];
            } catch (HandlerFailure $e) {
                throw $e;
            } catch (\Throwable $e) {
                $failures[] = [$name, $e];
            }
        }

        return null;
    }

    /** @param list<Failure> $failures */
    private static function describe(array $failures): string
    {
        return implode('; ', array_map(static fn(array $f): string => "{$f[0]}: {$f[1]->getMessage()}", $failures));
    }
}
