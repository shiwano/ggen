<?php

declare(strict_types=1);

namespace GGen\Tests;

use GGen\Device;
use GGen\DownloadProgress;
use GGen\GGen;
use GGen\GGenException;
use GGen\Internal\Binary;
use GGen\Internal\Bundle;
use GGen\Internal\Paths;
use GGen\Version;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class BinariesTest extends TestCase
{
    /** @var array<string, mixed> */
    private static array $fixtures = [];
    /** @var array<string, string> served path => body */
    private static array $files = [];
    private static string $release = '';
    private static string $base = '';
    private static string $runner = '';
    /** @var resource|null */
    private static $server = null;
    /** @var resource|null */
    private static $stalledServer = null;
    private static string $stalledBase = '';

    public static function setUpBeforeClass(): void
    {
        self::$fixtures = self::fixtures();
        self::$runner = Support::binaryDir();
        self::$files = [];
        foreach (self::$fixtures['binaries'] as $name => $binary) {
            self::$files["/binaries/{$name}"] = self::script($binary);
        }
        foreach (self::$fixtures['archives'] as $name => $archive) {
            $entries = [];
            foreach ($archive as $path => $file) {
                $entries[] = \is_string($file)
                    ? [$path, self::script(self::$fixtures['binaries'][$file]), 0o755]
                    : [$path, $file['text'] ?? substr(bin2hex(random_bytes(intdiv($file['random'] + 1, 2))), 0, $file['random']), 0o644];
            }
            self::$files["/archives/{$name}.zip"] = self::zip($entries);
        }
        self::$release = Support::temp('release');
        foreach (self::$files as $path => $body) {
            $file = self::$release . "/files{$path}";
            Paths::mkdir(\dirname($file));
            file_put_contents($file, $body);
        }
        self::serveManifest(['status' => 404]);
        $port = Support::freePort();
        self::$base = "http://127.0.0.1:{$port}";
        $server = proc_open(
            [PHP_BINARY, '-S', "127.0.0.1:{$port}", __DIR__ . '/release/router.php'],
            [0 => ['pipe', 'r'], 1 => ['file', self::$release . '/server.log', 'w'], 2 => ['file', self::$release . '/server.log', 'a']],
            $pipes,
            null,
            [...getenv(), 'GGEN_RELEASE_DIR' => self::$release, 'GGEN_RELEASE_VERSION' => Version::SERVER],
        );
        self::assertIsResource($server);
        self::$server = $server;
        $stalled = proc_open([PHP_BINARY, __DIR__ . '/release/stalled.php', self::$release . '/files/archives'], [0 => ['pipe', 'r'], 1 => ['pipe', 'w']], $stalledPipes);
        self::assertIsResource($stalled);
        self::$stalledServer = $stalled;
        self::$stalledBase = 'http://' . trim((string) fgets($stalledPipes[1]));
        for ($i = 0; $i < 100; ++$i) {
            $socket = @fsockopen('127.0.0.1', $port, $errno, $errstr, 0.1);
            if ($socket !== false) {
                fclose($socket);

                return;
            }
            usleep(50_000);
        }
        self::fail('the release server did not start');
    }

    public static function tearDownAfterClass(): void
    {
        foreach ([self::$server, self::$stalledServer] as $server) {
            if ($server !== null) {
                proc_terminate($server);
                proc_close($server);
            }
        }
        self::$server = self::$stalledServer = null;
        Support::remove(self::$release, self::$runner);
    }

    /** @return array<string, mixed> */
    private static function fixtures(): array
    {
        $fixtures = json_decode((string) file_get_contents(Support::root() . '/tests/conformance/binaries.json'), true, 512, JSON_THROW_ON_ERROR);
        self::assertIsArray($fixtures);

        return $fixtures;
    }

    /** @return iterable<string, array{array<string, mixed>}> */
    public static function cases(): iterable
    {
        foreach (self::fixtures()['cases'] as $case) {
            yield $case['name'] => [$case];
        }
    }

    /** @param array<string, mixed> $binary */
    public static function script(array $binary): string
    {
        $lines = ['#!/bin/sh'];
        if ($binary['probe'] ?? false) {
            $lines[] = '[ $# -eq 0 ] || exit 2';
        }
        if (\array_key_exists('exit', $binary)) {
            $lines[] = "exit {$binary['exit']}";
        }
        $devices = array_map(
            static fn(string $b): array => ['backend' => $b, 'index' => 0, 'name' => $b, 'memoryTotal' => 1],
            $binary['devices'] ?? [],
        );
        $version = $binary['version'] ?? Version::SERVER;
        $lines[] = "[ \"\$1\" = --version ] && { echo \"ggen {$version}\"; exit; }";
        if (isset($binary['print'])) {
            $lines[] = 'echo ' . escapeshellarg($binary['print']);
        } elseif (isset($binary['session'])) {
            $lines[] = '[ "$1" = session ] || exit 2';
            foreach ($binary['session']['start'] as $line) {
                $lines[] = "printf '%s\\n' " . escapeshellarg((string) json_encode($line, JSON_UNESCAPED_SLASHES));
            }
            foreach ($binary['session']['reply'] ?? [] as $answer) {
                $lines[] = 'read -r line';
                foreach ($answer as $line) {
                    $lines[] = "printf '%s\\n' " . escapeshellarg((string) json_encode($line, JSON_UNESCAPED_SLASHES));
                }
            }
        } else {
            $lines[] = "echo '" . json_encode(['devices' => $devices], JSON_UNESCAPED_SLASHES) . "'";
        }

        return implode("\n", $lines) . "\n";
    }

    /** @param list<array{string, string, int}> $entries */
    private static function zip(array $entries): string
    {
        $locals = '';
        $central = '';
        $offset = 0;
        foreach ($entries as [$name, $data, $mode]) {
            $body = (string) gzdeflate($data);
            $locals .= pack('VvvvvvVVVvv', 0x04034B50, 0, 0, 8, 0, 0, 0, \strlen($body), \strlen($data), \strlen($name), 0) . $name . $body;
            $central .= pack(
                'VvvvvvvVVVvvvvvVV',
                0x02014B50,
                0x0314,
                0,
                0,
                8,
                0,
                0,
                0,
                \strlen($body),
                \strlen($data),
                \strlen($name),
                0,
                0,
                0,
                0,
                (0o100000 | $mode) << 16,
                $offset,
            ) . $name;
            $offset += 30 + \strlen($name) + \strlen($body);
        }

        return $locals . $central . pack('VvvvvVVv', 0x06054B50, 0, 0, \count($entries), \count($entries), \strlen($central), $offset, 0);
    }

    /** @param array<string, mixed> $state */
    private static function serveManifest(array $state): void
    {
        file_put_contents(self::$release . '/manifest.json', json_encode($state));
    }

    /** @return list<string> */
    private static function requests(): array
    {
        $log = Binary::readText(self::$release . '/requests.log') ?? '';

        return array_values(array_filter(explode("\n", $log), static fn(string $l): bool => $l !== ''));
    }

    private static function platform(): string
    {
        return Binary::platform();
    }

    /**
     * @param array<string, mixed>|string $spec
     * @param callable(string): string    $path
     *
     * @return array{url: string, sha256: string, size: int}
     */
    private function entry(array|string $spec, callable $path): array
    {
        if (\is_array($spec) && \array_key_exists('status', $spec)) {
            return ['url' => self::$base . "/status/{$spec['status']}", 'sha256' => str_repeat('0', 64), 'size' => 1];
        }
        $stalled = $spec['stalled'] ?? null;
        $name = \is_string($spec) ? $spec : $stalled ?? $spec['archive'];
        $body = self::$files[$path($name)];

        return [
            'url' => $stalled === null ? self::$base . $path($name) : self::$stalledBase . "/stalled/{$name}.zip",
            'sha256' => $spec['sha256'] ?? hash('sha256', $body),
            'size' => \strlen($body),
        ];
    }

    /**
     * @param array<string, mixed> $spec
     *
     * @return array<string, mixed>
     */
    private function manifest(array $spec): array
    {
        $archives = [];
        foreach ($spec['archives'] as $backend => $archive) {
            $archives[self::platform() . "-{$backend}"] = $this->entry($archive, static fn(string $n): string => "/archives/{$n}.zip");
        }
        $result = ['version' => $spec['version'] ?? Version::SERVER, 'archives' => $archives];
        if (isset($spec['probe'])) {
            $result['probes'] = [self::platform() => $this->entry($spec['probe'], static fn(string $n): string => "/binaries/{$n}")];
        }

        return json_decode((string) json_encode($result), true);
    }

    private static function substitute(mixed $value, string $binaryDir): mixed
    {
        if (\is_string($value)) {
            return str_replace(['{platform}', '{version}', '{binaryDir}'], [self::platform(), Version::SERVER, $binaryDir], $value);
        }
        if (!\is_array($value)) {
            return $value;
        }
        $result = [];
        foreach ($value as $key => $item) {
            $result[\is_string($key) ? self::substitute($key, $binaryDir) : $key] = self::substitute($item, $binaryDir);
        }

        return $result;
    }

    /** @param array<string, mixed> $step */
    private function prepare(array $step, string $binaryDir): void
    {
        if (isset($step['release'])) {
            $release = $step['release'];
            self::serveManifest(\array_key_exists('status', $release)
                ? ['status' => $release['status']]
                : ['status' => 200, 'body' => json_encode($this->manifest($release), JSON_UNESCAPED_SLASHES)]);
        }
        if (isset($step['save'])) {
            Paths::mkdir("{$binaryDir}/" . Version::SERVER);
            file_put_contents("{$binaryDir}/" . Version::SERVER . '/manifest.json', json_encode($this->manifest($step['save']), JSON_UNESCAPED_SLASHES));
        }
        foreach ($step['write'] ?? [] as $path => $text) {
            Paths::mkdir(\dirname("{$binaryDir}/{$path}"));
            file_put_contents("{$binaryDir}/{$path}", $text);
        }
        if (isset($step['remove'])) {
            Paths::removeTree("{$binaryDir}/{$step['remove']}");
        }
        foreach ($step['age'] ?? [] as $path => $seconds) {
            touch("{$binaryDir}/{$path}", time() - $seconds);
        }
    }

    /**
     * @param array<string, mixed>        $step
     * @param list<DownloadProgress>      $reports
     * @param list<int>                   $at
     * @param list<GGen>                  $sessions
     */
    private function call(array $step, string $binaryDir, array &$reports, array &$at, \Throwable $thrown, array &$sessions): mixed
    {
        $throws = $step['resolve']['throw'] ?? $step['listDevices']['throw'] ?? false;
        $onDownload = static function (DownloadProgress $p) use (&$reports, &$at, $throws, $thrown): void {
            if ($throws) {
                throw $thrown;
            }
            $reports[] = $p;
            $at[] = hrtime(true);
        };
        if (isset($step['resolve'])) {
            return Binary::resolve(
                $binaryDir,
                $step['resolve']['backend'] ?? null,
                $step['resolve']['download'] ?? true,
                $onDownload,
                self::$base,
                $step['resolve']['pruneBinaries'] ?? true,
                $step['resolve']['idleTimeout'] ?? null,
            );
        }
        if (isset($step['listDevices'])) {
            return Binary::listDevices($binaryDir, $step['listDevices']['download'] ?? true, $onDownload, self::$base);
        }
        if (isset($step['open'])) {
            $backend = $step['open']['backend'];
            Binary::resolve($binaryDir, $backend, onDownload: $onDownload, releases: self::$base);
            $sessions[] = GGen::open(binaryDir: $binaryDir, backend: $backend);

            return null;
        }
        if (isset($step['instances'])) {
            GGen::instances(binaryDir: $binaryDir);

            return null;
        }
        if (isset($step['run'])) {
            $spec = $step['run'];
            self::assertNotSame([], $sessions, 'no session is open');

            return $sessions[\count($sessions) - 1]->run($spec['kind'], $spec['inputs'], id: $spec['id']);
        }
        if (isset($step['bundle'])) {
            $bundle = $step['bundle'];
            $models = Support::temp('models');
            try {
                Bundle::run(
                    ['binaryDir' => self::$runner, 'backend' => 'cpu', 'releases' => self::$base, 'engine' => 'fake'],
                    $bundle['models'] ?? [],
                    $bundle['platform'] ?? null,
                    $bundle['backends'] ?? [],
                    isset($bundle['backends']) ? $binaryDir : null,
                    $models,
                    verify: $bundle['verify'] ?? false,
                );
            } finally {
                Support::remove($models);
            }

            return null;
        }
        if (isset($step['defaultBinaryDir'])) {
            $default = $step['defaultBinaryDir'];
            $saved = [];
            foreach ($default['env'] as $name => $value) {
                $saved[$name] = getenv($name);
                putenv($value === null ? $name : "{$name}={$value}");
            }
            try {
                return ['path' => Binary::defaultBinaryDir()];
            } finally {
                foreach ($saved as $name => $value) {
                    putenv($value === false ? $name : "{$name}={$value}");
                }
            }
        }

        return null;
    }

    /**
     * @param array<string, mixed> $step
     * @param list<GGen>           $sessions
     */
    private function runStep(array $step, string $binaryDir, array &$sessions): void
    {
        $this->prepare($step, $binaryDir);
        @unlink(self::$release . '/requests.log');
        $reports = [];
        $at = [];
        $value = null;
        $error = null;
        $thrown = new GGenException('INTERNAL', 'thrown by onDownload');
        try {
            $value = $this->call($step, $binaryDir, $reports, $at, $thrown, $sessions);
        } catch (\Throwable $e) {
            $error = $e;
        }
        $expect = $step['expect'] ?? [];
        if ($expect['thrown'] ?? false) {
            self::assertSame($thrown, $error);
        } elseif (isset($expect['error'])) {
            self::assertInstanceOf(GGenException::class, $error, 'the step succeeded');
            self::assertSame($expect['error']['code'], $error->errorCode, $error->getMessage());
            if (isset($expect['error']['message'])) {
                self::assertMatchesRegularExpression('~' . str_replace('~', '\~', $expect['error']['message']) . '~', $error->getMessage());
            }
        } elseif ($error !== null) {
            throw $error;
        }
        $this->check($step, $expect, $value, $binaryDir, $reports, $at);
    }

    /**
     * @param array<string, mixed>   $step
     * @param array<string, mixed>   $expect
     * @param list<DownloadProgress> $reports
     * @param list<int>              $at
     */
    private function check(array $step, array $expect, mixed $value, string $binaryDir, array $reports, array $at): void
    {
        if (\array_key_exists('backend', $expect)) {
            self::assertIsArray($value);
            self::assertSame($expect['backend'], $value['backend']);
        }
        if (\array_key_exists('path', $expect)) {
            self::assertIsArray($value);
            self::assertSame(Paths::absolute($expect['path']), Paths::absolute($value['path']));
            if (isset($step['resolve']) && !Paths::windows()) {
                self::assertTrue(is_executable($value['path']));
            }
        }
        if (isset($expect['devices'])) {
            $devices = array_map(static fn(string $b): Device => new Device($b, 0, $b, 1), $expect['devices']);
            self::assertEquals($devices, $value);
        }
        foreach ($expect['files'] ?? [] as $path => $text) {
            self::assertSame($text, file_get_contents("{$binaryDir}/{$path}"), $path);
        }
        if (isset($expect['downloaded'])) {
            $size = \strlen(self::$files["/archives/{$expect['downloaded']}.zip"]);
            $downloaded = $reports === [] ? null : $reports[\count($reports) - 1];
            self::assertSame([$size, $size], [$downloaded?->completed, $downloaded?->total]);
        }
        if ($expect['throttled'] ?? false) {
            self::assertTrue(isset($reports[0]) && $reports[0]->completed < $reports[0]->total, 'the first report precedes the end');
            for ($i = 1; $i < \count($reports) - 1; $i++) {
                $gap = ($at[$i] - $at[$i - 1]) / 1e6;
                self::assertGreaterThanOrEqual(250, $gap, "report {$i} came {$gap} ms after the one before");
            }
        }
        if (isset($expect['requests'])) {
            self::assertSame($expect['requests'], self::requests());
        }
        foreach ($expect['entries'] ?? [] as $dir => $expected) {
            $path = "{$binaryDir}/{$dir}";
            $actual = array_values(array_diff(is_dir($path) ? (scandir($path) ?: []) : [], ['.', '..']));
            sort($expected);
            sort($actual);
            self::assertSame($expected, $actual, (string) $dir);
        }
        if (isset($expect['saved'])) {
            self::assertEquals($this->manifest($expect['saved']), json_decode((string) file_get_contents("{$binaryDir}/" . Version::SERVER . '/manifest.json'), true));
        }
    }

    /** @param array<string, mixed> $case */
    #[DataProvider('cases')]
    public function testCase(array $case): void
    {
        foreach ($case['skip'] ?? [] as $prefix) {
            if (str_starts_with(self::platform(), $prefix)) {
                self::markTestSkipped('not on ' . self::platform());
            }
        }
        $dir = Support::temp('binaries');
        self::serveManifest(['status' => 404]);
        $sessions = [];
        try {
            foreach ($case['steps'] as $step) {
                $this->runStep(self::substitute($step, $dir), $dir, $sessions);
            }
        } finally {
            foreach (array_reverse($sessions) as $session) {
                $session->close();
            }
            Support::remove($dir);
        }
    }

    public function testABinaryWhosePathHasASpaceRunsWithoutArguments(): void
    {
        $dir = Support::temp('with space');
        try {
            $probe = "{$dir}/a probe";
            file_put_contents($probe, self::script(['devices' => ['cpu'], 'probe' => true]));
            chmod($probe, 0o755);
            self::assertSame(['cpu'], array_map(static fn(Device $d): string => $d->backend, Binary::probeDevices($probe)));
        } finally {
            Support::remove($dir);
        }
    }

    public function testASavedManifestWithInvalidUtf8IsUnreadable(): void
    {
        $dir = Support::temp('manifest');
        try {
            $entry = '{"url":"http://a/' . "\xff" . '","sha256":"' . str_repeat('0', 64) . '","size":1}';
            file_put_contents("{$dir}/manifest.json", '{"version":"' . Version::SERVER . '","archives":{"x":' . $entry . '}}');
            self::assertNull(Binary::savedManifest($dir, Version::SERVER));
        } finally {
            Support::remove($dir);
        }
    }

    public function testWithoutHomeTheDefaultBinaryDirIsUnderTheHomeOfTheUser(): void
    {
        if (!\function_exists('posix_getpwuid')) {
            self::markTestSkipped('posix is not available');
        }
        $saved = [];
        foreach (['GGEN_BINARY_DIR', 'XDG_CACHE_HOME', 'HOME'] as $name) {
            $saved[$name] = getenv($name);
            putenv($name);
        }
        try {
            $entry = posix_getpwuid(posix_geteuid());
            self::assertIsArray($entry);
            self::assertSame("{$entry['dir']}/.cache/ggen/bin", Binary::defaultBinaryDir());
        } finally {
            foreach ($saved as $name => $value) {
                putenv($value === false ? $name : "{$name}={$value}");
            }
        }
    }

    public function testThePackageRunsTheServerOfThisTree(): void
    {
        $cargo = (string) file_get_contents(Support::root() . '/Cargo.toml');
        self::assertSame(1, preg_match('/^\[package\][^\[]*?^version = "([^"]+)"/ms', $cargo, $m));
        self::assertSame($m[1], Version::SERVER);
    }
}
