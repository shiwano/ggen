<?php

declare(strict_types=1);

namespace GGen\Tests;

use GGen\Cancellation;
use GGen\GGen;
use GGen\GGenException;
use GGen\GGenServer;
use GGen\Progress;
use GGen\Result;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class SessionsTest extends TestCase
{
    use ChecksOutputs;

    private static string $bin = '';

    private string $dir = '';
    /** @var list<GGen> */
    private array $sessions = [];
    /** @var list<GGenServer> */
    private array $servers = [];
    /** The job started last, suspended in its progress callback. */
    private ?\Fiber $started = null;
    private ?Cancellation $cancellation = null;

    public static function setUpBeforeClass(): void
    {
        self::$bin = Support::binaryDir();
    }

    public static function tearDownAfterClass(): void
    {
        Support::remove(self::$bin);
    }

    protected function setUp(): void
    {
        $this->dir = Support::temp('sessions');
    }

    protected function tearDown(): void
    {
        try {
            if ($this->started !== null) {
                $this->cancel();
            }
        } catch (GGenException) {
        }
        foreach ([...array_reverse($this->sessions), ...array_reverse($this->servers)] as $open) {
            $open->close();
        }
        Support::remove($this->dir);
    }

    /** @return iterable<string, array{list<array<string, mixed>>}> */
    public static function cases(): iterable
    {
        $fixture = json_decode((string) file_get_contents(Support::root() . '/tests/conformance/sessions.json'), true, 512, JSON_THROW_ON_ERROR);
        foreach ($fixture['cases'] as $case) {
            yield $case['name'] => [$case['steps']];
        }
    }

    /** @param list<array<string, mixed>> $steps */
    #[DataProvider('cases')]
    public function testCase(array $steps): void
    {
        foreach ($steps as $step) {
            $this->check($this->substitute($step));
        }
        $this->addToAssertionCount(1);
    }

    private function substitute(mixed $value): mixed
    {
        if (\is_string($value)) {
            $url = $this->servers === [] ? '{url}' : end($this->servers)->url;

            return str_replace(['{dir}', '{url}'], [$this->dir, $url], $value);
        }
        if (!\is_array($value)) {
            return $value;
        }
        if (\is_int($value['$repeat'] ?? null)) {
            return str_repeat('a', $value['$repeat']);
        }

        return array_map($this->substitute(...), $value);
    }

    /** @param array<string, mixed> $step */
    private function check(array $step): void
    {
        $expect = $step['expect'] ?? [];
        $value = null;
        $error = null;
        try {
            $value = $this->act($step);
        } catch (GGenException $e) {
            $error = $e;
        }
        if (isset($expect['error']) || isset($expect['cancelled'])) {
            self::assertNotNull($error, 'the step succeeded');
            self::assertSame($expect['error']['code'] ?? 'CANCELLED', $error->errorCode, $error->getMessage());
            if (isset($expect['error']['field'])) {
                self::assertSame($expect['error']['field'], $error->field);
            }
            if (isset($expect['error']['stderr'])) {
                self::assertMatchesRegularExpression("~{$expect['error']['stderr']}~", (string) $error->stderr);
            }

            return;
        }
        if ($error !== null) {
            throw $error;
        }
        if (isset($expect['url'])) {
            self::assertInstanceOf(GGenServer::class, $value);
            self::assertMatchesRegularExpression("~{$expect['url']}~", $value->url);
        }
        if (isset($expect['outputs'])) {
            self::assertInstanceOf(Result::class, $value);
            $this->checkOutputs($value, $expect['outputs']);
        }
        if ($expect['expires'] ?? false) {
            self::assertInstanceOf(Result::class, $value);
            $deadline = microtime(true) + 30;
            foreach ($value->names() as $name) {
                foreach (self::files($value[$name]) as $output) {
                    $file = $output->file();
                    while (is_file($file)) {
                        self::assertLessThan($deadline, microtime(true), "{$file} outlived outputTtl");
                        usleep(50_000);
                        clearstatcache();
                    }
                }
            }
        }
    }

    /** @param array<string, mixed> $step */
    private function act(array $step): GGenServer|Result|null
    {
        $local = ['backend' => 'cpu', 'engine' => 'fake', 'modelDir' => "{$this->dir}/models"];
        foreach ($step['write'] ?? [] as $path => $text) {
            @mkdir(\dirname("{$this->dir}/{$path}"), 0o777, true);
            file_put_contents("{$this->dir}/{$path}", $text);
        }
        if (isset($step['serve'])) {
            return $this->servers[] = GGen::serve(...['binaryDir' => self::$bin, ...$local, ...$step['serve']]);
        }
        if (isset($step['open'])) {
            $base = isset($step['open']['url']) ? [] : $local;
            $this->sessions[] = GGen::open(...['binaryDir' => self::$bin, ...$base, ...$step['open']]);
        }
        if (isset($step['run'])) {
            if ($this->started !== null) {
                self::markTestSkipped('run blocks its caller, so no other call is made while a job runs');
            }

            return $this->session()->run(...$step['run']);
        }
        if (isset($step['start'])) {
            $this->start($step['start']);
        }
        if (isset($step['cancel'])) {
            try {
                $this->cancel();
                self::fail('the cancelled job succeeded');
            } catch (GGenException $e) {
                self::assertSame('CANCELLED', $e->errorCode, $e->getMessage());
            }
        }
        if (isset($step['kill'])) {
            $this->kill(($step['kill'] === 'server' ? $this->server() : $this->session())->pid());
        }
        if (isset($step['close'])) {
            $this->session()->close();
            array_pop($this->sessions);
        }
        if (isset($step['closeServer'])) {
            $this->server()->close();
        }
        if (isset($step['waitServer'])) {
            $this->server()->wait();
        }

        return null;
    }

    private function session(): GGen
    {
        self::assertNotSame([], $this->sessions, 'no session is open');

        return end($this->sessions);
    }

    private function server(): GGenServer
    {
        self::assertNotSame([], $this->servers, 'no server was started');

        return end($this->servers);
    }

    /** @param array<string, mixed> $job */
    private function start(array $job): void
    {
        $this->cancellation = $cancellation = new Cancellation();
        $suspended = false;
        $onProgress = static function (Progress $p) use (&$suspended): void {
            if ($p->fraction !== null && !$suspended) {
                $suspended = true;
                \Fiber::suspend();
            }
        };
        $fiber = new \Fiber(fn(): Result => $this->session()->run(...$job, onProgress: $onProgress, cancellation: $cancellation));
        $fiber->start();
        self::assertTrue($fiber->isSuspended(), 'the job ended');
        $this->started = $fiber;
    }

    /** Cancels the job started last and waits until it ends. */
    private function cancel(): void
    {
        $started = $this->started;
        self::assertNotNull($started, 'no job was started');
        $this->started = null;
        $this->cancellation?->cancel();
        $started->resume();
    }

    private function kill(int $pid): void
    {
        if (!\function_exists('posix_kill')) {
            self::markTestSkipped('posix is not available');
        }
        posix_kill($pid, SIGKILL);
        // The client reaps its child later, so a zombie is gone.
        while (!\in_array(substr(trim((string) shell_exec("ps -o stat= -p {$pid}")), 0, 1), ['', 'Z'], true)) {
            usleep(10_000);
        }
    }
}
