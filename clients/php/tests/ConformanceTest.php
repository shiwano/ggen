<?php

declare(strict_types=1);

namespace GGen\Tests;

use GGen\Cancellation;
use GGen\GGen;
use GGen\GGenException;
use GGen\LogRecord;
use GGen\Progress;
use GGen\Result;
use PHPUnit\Framework\AssertionFailedError;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class ConformanceTest extends TestCase
{
    use ChecksOutputs;

    private static ?GGen $ggen = null;
    /** @var list<string> */
    private static array $dirs = [];

    public static function setUpBeforeClass(): void
    {
        self::$dirs = [Support::binaryDir(), Support::temp('models')];
        self::$ggen = GGen::open(binaryDir: self::$dirs[0], modelDir: self::$dirs[1], backend: 'cpu', engine: 'fake');
    }

    public static function tearDownAfterClass(): void
    {
        self::$ggen?->close();
        self::$ggen = null;
        Support::remove(...self::$dirs);
    }

    /** @return iterable<string, array{array<string, mixed>}> */
    public static function cases(): iterable
    {
        $fixture = json_decode((string) file_get_contents(Support::root() . '/tests/conformance/cases.json'), true, 512, JSON_THROW_ON_ERROR);
        foreach ($fixture['cases'] as $case) {
            yield $case['name'] => [$case];
        }
    }

    /** @param array<string, mixed> $case */
    #[DataProvider('cases')]
    public function testCase(array $case): void
    {
        $ggen = self::$ggen;
        self::assertNotNull($ggen);
        /** @var list<Progress> $progress */
        $progress = [];
        /** @var list<LogRecord> $logged */
        $logged = [];
        $cancellation = new Cancellation();
        $onProgress = static function (Progress $p) use (&$progress, $case, $cancellation): void {
            $progress[] = $p;
            if (($case['cancel'] ?? null) === 'onProgress' && $p->fraction !== null) {
                $cancellation->cancel();
            }
        };
        $onLog = static function (LogRecord $record) use (&$logged): void {
            $logged[] = $record;
        };
        /** @var array<string, mixed> $expect */
        $expect = $case['expect'];
        $result = null;
        $error = null;
        $cwd = (string) getcwd();
        if (isset($case['cwd'])) {
            chdir(Support::root() . '/tests/conformance/' . $case['cwd']);
        }
        try {
            if (isset($case['fetch'])) {
                $ggen->fetch($case['fetch'], $case['components'] ?? null, onProgress: $onProgress, onLog: $onLog, cancellation: $cancellation, verify: $case['verify'] ?? false);
            } else {
                $result = $ggen->run(
                    $case['kind'],
                    self::resolveMedia($case['inputs']),
                    $case['formats'] ?? null,
                    id: \is_array($case['id'] ?? null) ? "\xff" : $case['id'] ?? null,
                    onProgress: $onProgress,
                    onLog: $onLog,
                    cancellation: $cancellation,
                );
            }
        } catch (GGenException $e) {
            $error = $e;
        } finally {
            chdir($cwd);
        }
        if (isset($expect['error']) || isset($expect['cancelled'])) {
            self::assertNotNull($error, 'the job succeeded');
            $this->checkError($error, isset($expect['cancelled']) ? ['code' => 'CANCELLED'] : $expect['error'], $logged);

            return;
        }
        if ($error !== null) {
            throw $error;
        }
        if ($result !== null) {
            $this->checkResult($result, $expect, $progress);
        } else {
            $this->addToAssertionCount(1);
        }
    }

    private static function resolveMedia(mixed $value): mixed
    {
        if (!\is_array($value)) {
            return $value;
        }
        if (\is_string($value['$media'] ?? null)) {
            return Support::media($value['$media']);
        }
        if (\is_string($value['$relative'] ?? null)) {
            return $value['$relative'];
        }
        if ($value['$notFinite'] ?? false) {
            return NAN;
        }
        if (\is_int($value['$nested'] ?? null)) {
            $nested = [];
            for ($i = 1; $i < $value['$nested']; ++$i) {
                $nested = [$nested];
            }

            return $nested;
        }

        return array_map(self::resolveMedia(...), $value);
    }

    /**
     * @param array<string, mixed> $expected
     * @param list<LogRecord>      $logged
     */
    private function checkError(GGenException $error, array $expected, array $logged): void
    {
        self::assertSame($expected['code'], $error->errorCode, $error->getMessage());
        if (\array_key_exists('field', $expected)) {
            self::assertSame($expected['field'], $error->field);
        }
        if (\array_key_exists('message', $expected)) {
            self::assertSame($expected['message'], $error->getMessage());
        }
        if (($expected['log'] ?? false) === true) {
            self::assertNotEmpty($error->log ?? [], 'log');
            self::assertEquals($error->log, $logged);
        }
    }

    /**
     * @param array<string, mixed> $expect
     * @param list<Progress>       $progress
     */
    private function checkResult(Result $result, array $expect, array $progress): void
    {
        if (isset($expect['outputs'])) {
            $this->checkOutputs($result, $expect['outputs']);
        }
        foreach ($expect['contents'] ?? [] as $name => $contents) {
            $output = $result[$name];
            self::assertTrue(method_exists($output, 'read'), "{$name}: no contents");
            $this->contains($output->read(), $contents, $name);
        }
        if (isset($expect['request'])) {
            $this->contains($result->request, $expect['request'], 'request');
        }
        if (isset($expect['progress'])) {
            $matched = false;
            foreach ($progress as $p) {
                try {
                    $this->contains($p, $expect['progress'], 'progress');
                    $matched = true;

                    break;
                } catch (AssertionFailedError) {
                }
            }
            self::assertTrue($matched, 'no progress matches ' . json_encode($expect['progress']));
        }
    }
}
