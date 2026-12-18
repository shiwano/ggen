<?php

declare(strict_types=1);

namespace GGen\Tests;

use GGen\GGen;
use GGen\GGenException;
use GGen\Provision;
use GGen\Runpod;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class RunpodTest extends TestCase
{
    private const KEY = 'conformance-key';

    private string $bin;
    /** @var resource|null */
    private $fake;
    /** @var resource|null */
    private $fakeStdin;
    private string $control = '';
    /** @var array<string, string|false> */
    private array $savedEnv = [];

    protected function setUp(): void
    {
        $this->bin = Support::binaryDir();
        $root = Support::root();
        $process = proc_open(
            ["{$root}/target/debug/ggen-fake-provider", 'runpod', '--ggen', Support::binary(), '--api-key', self::KEY, '--lease-ttl', '1'],
            [0 => ['pipe', 'r'], 1 => ['pipe', 'w'], 2 => STDERR],
            $pipes,
        );
        if (!\is_resource($process)) {
            throw new \RuntimeException('cannot start ggen-fake-provider');
        }
        $this->fake = $process;
        $this->fakeStdin = $pipes[0];
        $line = (string) fgets($pipes[1]);
        fclose($pipes[1]);
        $started = json_decode($line, true);
        if (!\is_array($started) || !\is_string($started['control'] ?? null) || !\is_array($started['env'] ?? null)) {
            throw new \RuntimeException("ggen-fake-provider printed {$line}");
        }
        $this->control = $started['control'];
        foreach ([...$started['env'], 'RUNPOD_API_KEY' => self::KEY] as $name => $value) {
            $this->savedEnv[(string) $name] = getenv((string) $name);
            putenv("{$name}={$value}");
        }
    }

    protected function tearDown(): void
    {
        if ($this->fakeStdin !== null) {
            fclose($this->fakeStdin);
        }
        if ($this->fake !== null) {
            proc_close($this->fake);
        }
        foreach ($this->savedEnv as $name => $value) {
            putenv($value === false ? $name : "{$name}={$value}");
        }
        Support::remove($this->bin);
    }

    /** @return iterable<string, array{list<array<string, mixed>>}> */
    public static function cases(): iterable
    {
        $fixture = json_decode((string) file_get_contents(Support::root() . '/tests/conformance/runpod.json'), true, 512, JSON_THROW_ON_ERROR);
        foreach ($fixture['cases'] as $case) {
            yield $case['name'] => [$case['steps']];
        }
    }

    /** @param list<array<string, mixed>> $steps */
    #[DataProvider('cases')]
    public function testCase(array $steps): void
    {
        /** @var list<GGen> $sessions */
        $sessions = [];
        try {
            foreach ($steps as $i => $step) {
                $at = "step {$i}";
                /** @var array<string, mixed> $expect */
                $expect = $step['expect'] ?? [];
                $result = [];
                try {
                    $result = $this->step($step, $sessions);
                    self::assertArrayNotHasKey('error', $expect, "{$at}: expected a failure");
                } catch (GGenException $e) {
                    if (!isset($expect['error'])) {
                        throw $e;
                    }
                    self::assertSame($expect['error']['code'], $e->errorCode, "{$at}: {$e->getMessage()}");
                    if (isset($expect['error']['message'])) {
                        self::assertMatchesRegularExpression('#' . str_replace('#', '\#', $expect['error']['message']) . '#', $e->getMessage());
                    }
                }
                if (isset($expect['provision'])) {
                    self::assertSame($expect['provision'], $result['provision'] ?? null, $at);
                }
                if (isset($expect['outputs'])) {
                    $this->contains($result['outputs'] ?? null, $expect['outputs'], "{$at}.outputs");
                }
                foreach (['instances', 'stopped'] as $key) {
                    if (isset($expect[$key])) {
                        $this->containsAll($result[$key] ?? null, $expect[$key], "{$at}.{$key}");
                    }
                }
                if (isset($expect['created'])) {
                    $this->containsAll($this->call('GET', 'created'), $expect['created'], "{$at}.created");
                }
                if (isset($expect['pods'])) {
                    $this->containsAll($this->pods(), $expect['pods'], "{$at}.pods");
                }
            }
        } finally {
            foreach (array_reverse($sessions) as $ggen) {
                $ggen->close();
            }
        }
    }

    public function testThePodOfASessionThatExitsUnexpectedlyStopsOnceItsLeaseExpires(): void
    {
        $this->call('PATCH', 'state', ['placeable' => ['A']]);
        $ggen = GGen::open(binaryDir: $this->bin, runpod: new Runpod(gpu: 'A', name: 'crash'));
        posix_kill($ggen->pid(), SIGKILL);
        $ggen->close();
        self::assertCount(1, $this->pods());
        usleep(1_500_000);
        $stopped = GGen::stopInstances(names: ['crash'], binaryDir: $this->bin);
        self::assertSame('crash', $stopped[0]->name ?? null);
        self::assertSame([], $this->pods());
    }

    public function testAThrowingOnProvisionFailsOpenAndThePodIsStopped(): void
    {
        $this->call('PATCH', 'state', ['placeable' => ['A']]);
        $thrown = new \RuntimeException('from onProvision');
        try {
            GGen::open(binaryDir: $this->bin, runpod: new Runpod(gpu: 'A'), onProvision: static function () use ($thrown): void {
                throw $thrown;
            });
            self::fail('open succeeded');
        } catch (\RuntimeException $e) {
            self::assertSame($thrown, $e);
        }
        for ($i = 0; $i < 100 && $this->pods() !== []; ++$i) {
            usleep(100_000);
        }
        self::assertSame([], $this->pods());
    }

    public function testAnInterruptedOpenStopsThePodItCreated(): void
    {
        if (!\function_exists('pcntl_alarm')) {
            self::markTestSkipped('pcntl is not available');
        }
        $this->call('PATCH', 'state', ['placeable' => ['A'], 'startingReads' => 1000]);
        $interrupt = new \RuntimeException('interrupted');
        $async = pcntl_async_signals(true);
        pcntl_signal(\SIGALRM, static function () use ($interrupt): void {
            throw $interrupt;
        });
        try {
            GGen::open(binaryDir: $this->bin, runpod: new Runpod(gpu: 'A'), onProvision: static function (Provision $p): void {
                if ($p->status === 'starting') {
                    pcntl_alarm(1);
                }
            });
            self::fail('open succeeded');
        } catch (\RuntimeException $e) {
            self::assertSame($interrupt, $e);
        } finally {
            pcntl_alarm(0);
            pcntl_signal(\SIGALRM, \SIG_DFL);
            pcntl_async_signals($async);
        }
        self::assertSame([], $this->pods());
    }

    public function testOptionsOfAnotherModeOrOutOfRangeAreInvalidOnTheirField(): void
    {
        $models = Support::temp('models');
        try {
            $invalid = [
                'modelDir' => fn() => GGen::open(binaryDir: $this->bin, runpod: new Runpod('A'), modelDir: $models),
                'url' => fn() => GGen::open(binaryDir: $this->bin, runpod: new Runpod('A'), url: 'http://x'),
                'runpod.name' => fn() => GGen::open(binaryDir: $this->bin, runpod: new Runpod('A', name: 'Bad')),
                'runpod.gpu' => fn() => GGen::open(binaryDir: $this->bin, runpod: new Runpod([])),
                'runpod.containerDisk' => fn() => GGen::open(binaryDir: $this->bin, runpod: new Runpod('A', containerDisk: 0)),
                'runpod.unusedTimeout' => fn() => GGen::open(binaryDir: $this->bin, runpod: new Runpod('A', unusedTimeout: 59)),
                'onProvision' => fn() => GGen::open(binaryDir: $this->bin, onProvision: static function (Provision $p): void {}),
            ];
            foreach ($invalid as $field => $open) {
                try {
                    $open()->close();
                    self::fail("{$field}: open succeeded");
                } catch (GGenException $e) {
                    self::assertSame(['INPUT_INVALID', $field], [$e->errorCode, $e->field], $e->getMessage());
                }
            }
        } finally {
            Support::remove($models);
        }
    }

    /**
     * @param array<string, mixed> $step
     * @param list<GGen>           $sessions
     *
     * @return array<string, mixed>
     */
    private function step(array $step, array &$sessions): array
    {
        if (isset($step['fake'])) {
            $this->call('PATCH', 'state', $step['fake']);

            return [];
        }
        if (isset($step['open'])) {
            $open = $step['open'];
            $provision = [];
            $sessions[] = GGen::open(
                binaryDir: $this->bin,
                hfToken: $open['hfToken'] ?? null,
                civitaiToken: $open['civitaiToken'] ?? null,
                apiKey: $open['ggenApiKey'] ?? null,
                runpod: new Runpod($open['gpu'], $open['name'] ?? null, $open['containerDisk'] ?? null, $open['unusedTimeout'] ?? null, $open['apiKey'] ?? null),
                onProvision: static function (Provision $p) use (&$provision): void {
                    if (end($provision) !== $p->status) {
                        $provision[] = $p->status;
                    }
                },
            );

            return ['provision' => $provision];
        }
        if (isset($step['connect'])) {
            $connect = $step['connect'];
            $instance = null;
            foreach (GGen::instances(binaryDir: $this->bin) as $candidate) {
                if ($candidate->name === $connect['name']) {
                    $instance = $candidate;
                }
            }
            self::assertNotNull($instance, "no instance named {$connect['name']}");
            $sessions[] = GGen::open(binaryDir: $this->bin, url: $instance->url, apiKey: $connect['ggenApiKey'] ?? null);

            return [];
        }
        if (isset($step['generate'])) {
            $ggen = end($sessions);
            self::assertNotFalse($ggen);

            return ['outputs' => $ggen->generate($step['generate']['kind'], $step['generate']['inputs'])];
        }
        if (isset($step['close'])) {
            array_pop($sessions)?->close();

            return [];
        }
        if (isset($step['instances'])) {
            return ['instances' => GGen::instances($step['instances']['apiKey'] ?? null, $this->bin)];
        }
        if (isset($step['stop'])) {
            $stop = $step['stop'];

            return ['stopped' => GGen::stopInstances($stop['names'] ?? null, $stop['force'] ?? false, $stop['apiKey'] ?? null, $this->bin)];
        }

        throw new \LogicException('no action in ' . json_encode($step));
    }

    /** @return list<mixed> */
    private function pods(): array
    {
        $pods = $this->call('GET', 'instances');
        self::assertIsList($pods);

        return $pods;
    }

    private function call(string $method, string $path, mixed $body = null): mixed
    {
        $http = ['method' => $method, 'ignore_errors' => true];
        if ($body !== null) {
            $http['content'] = json_encode($body, JSON_THROW_ON_ERROR);
            $http['header'] = "Content-Type: application/json\r\n";
        }
        $stream = fopen("{$this->control}/{$path}", 'rb', false, stream_context_create(['http' => $http]));
        self::assertNotFalse($stream);
        try {
            $text = (string) stream_get_contents($stream);
            $headers = stream_get_meta_data($stream)['wrapper_data'] ?? [];
            self::assertIsArray($headers);
            self::assertMatchesRegularExpression('#^HTTP/\S+ 200#', (string) ($headers[0] ?? ''), $text);
        } finally {
            fclose($stream);
        }

        return json_decode($text, true, 512, JSON_THROW_ON_ERROR);
    }

    /** @param list<mixed> $expected */
    private function containsAll(mixed $actual, array $expected, string $path): void
    {
        self::assertIsList($actual, "{$path}: not a list");
        self::assertCount(\count($expected), $actual, "{$path}: " . json_encode($actual));
        foreach ($expected as $i => $item) {
            $this->contains($actual[$i], $item, "{$path}[{$i}]");
        }
    }

    private function contains(mixed $actual, mixed $expected, string $path): void
    {
        if (!\is_array($expected) || array_is_list($expected)) {
            self::assertEquals($expected, $actual, $path);

            return;
        }
        if (\is_array($expected['$suffix'] ?? null)) {
            self::assertIsList($actual, "{$path}: not a list");
            self::assertSame($expected['$suffix'], \array_slice($actual, -\count($expected['$suffix'])), $path);

            return;
        }
        self::assertNotNull($actual, $path);
        foreach ($expected as $key => $value) {
            $this->contains(self::attribute($actual, (string) $key), $value, "{$path}.{$key}");
        }
    }

    private static function attribute(mixed $actual, string $key): mixed
    {
        if ($actual instanceof \ArrayAccess) {
            return $actual[$key] ?? null;
        }
        if (\is_array($actual)) {
            return $actual[$key] ?? null;
        }
        if (\is_object($actual) && property_exists($actual, $key)) {
            return $actual->{$key};
        }

        return null;
    }
}
