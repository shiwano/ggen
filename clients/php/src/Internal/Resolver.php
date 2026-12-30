<?php

declare(strict_types=1);

namespace GGen\Internal;

use GGen\DownloadProgress;
use GGen\GGenException;
use GGen\Version;

/**
 * Chooses the backend and makes its binary ready, for one call.
 *
 * @internal
 *
 * @phpstan-import-type Manifest from Binary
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

    /** @return list<string> */
    private function installed(): array
    {
        $names = is_dir($this->binaryDir) ? (scandir($this->binaryDir) ?: []) : [];
        $backends = [];
        foreach ($names as $name) {
            if (!str_starts_with($name, "{$this->platform}-")) {
                continue;
            }
            $backend = substr($name, \strlen($this->platform) + 1);
            if (\in_array($backend, Binary::BACKENDS, true) && is_file(Binary::executable($this->binaryDir, $backend))) {
                $backends[] = $backend;
            }
        }

        return $backends;
    }

    /** @return array{backend: string, missing: bool} */
    private function detect(bool $remote): array
    {
        if ($this->platform === 'darwin-arm64') {
            return ['backend' => 'metal', 'missing' => false];
        }
        $installed = $this->installed();
        $source = null;
        $unreachable = '';
        $consulted = false;
        if ($this->download) {
            $local = $this->known();
            if (!$remote && $local !== null) {
                $source = $local;
            } elseif ($remote || array_intersect(Binary::AUTO_ORDER, $installed) === []) {
                $consulted = true;
                try {
                    $source = $this->merged();
                } catch (\Throwable $e) {
                    $unreachable = " ({$e->getMessage()})";
                }
            }
        }
        $archives = $source['archives'] ?? [];
        $candidates = array_values(array_filter(
            Binary::AUTO_ORDER,
            fn(string $b): bool => \in_array($b, $installed, true) || isset($archives["{$this->platform}-{$b}"]),
        ));
        if ($candidates === []) {
            $where = $this->download ? "{$this->binaryDir} or the manifest of {$this->version}" : $this->binaryDir;
            throw new GGenException('BINARY_UNAVAILABLE', "no ggen binary for {$this->platform} in {$where}{$unreachable}");
        }
        if (($consulted || !$this->download) && $candidates === ['cpu']) {
            return ['backend' => 'cpu', 'missing' => false];
        }
        $order = [
            ...array_filter($candidates, static fn(string $b): bool => $b === 'cpu'),
            ...array_filter($candidates, static fn(string $b): bool => $b !== 'cpu' && \in_array($b, $installed, true)),
            ...array_filter($candidates, static fn(string $b): bool => $b !== 'cpu' && !\in_array($b, $installed, true)),
        ];
        $probe = $source['probes'][$this->platform] ?? null;
        /** @var list<array{string, callable(): list<\GGen\Device>}> $listers */
        $listers = array_map(
            fn(string $b): array => [$b, fn(): array => Binary::devices($this->ensureBackend($b))],
            array_values(array_filter($order, static fn(string $b): bool => $probe === null || \in_array($b, $installed, true))),
        );
        if ($probe !== null && array_diff($order, $installed) !== []) {
            $listers[] = ['ggen-probe', fn(): array => Binary::probeDevices(Binary::ensureProbe($this->binaryDir, $probe))];
        }
        $failures = [];
        foreach ($listers as [$name, $list]) {
            try {
                $available = array_map(static fn(\GGen\Device $d): string => $d->backend, $list());
            } catch (HandlerFailure $e) {
                throw $e;
            } catch (\Throwable $e) {
                $failures[] = "{$name}: {$e->getMessage()}";
                continue;
            }
            $usable = array_values(array_filter($candidates, static fn(string $b): bool => \in_array($b, $available, true)));
            if ($usable !== []) {
                $index = array_search($usable[0], Binary::AUTO_ORDER, true);
                $better = \array_slice(Binary::AUTO_ORDER, 0, $index === false ? 0 : $index);
                $missing = false;
                if ($this->download && !$consulted) {
                    foreach ($better as $b) {
                        if (\in_array($b, $available, true) && !\in_array($b, $installed, true) && !isset($archives["{$this->platform}-{$b}"])) {
                            $missing = true;
                        }
                    }
                }

                return ['backend' => $usable[0], 'missing' => $missing];
            }
            $failures[] = "{$name}: none of " . implode(', ', $candidates) . ' has a device';
            break;
        }
        throw new GGenException('BINARY_UNAVAILABLE', "no ggen backend for {$this->platform} runs here (" . implode('; ', $failures) . ')');
    }
}
