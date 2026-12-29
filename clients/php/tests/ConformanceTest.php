<?php

declare(strict_types=1);

namespace GGen\Tests;

use GGen\Audio;
use GGen\Beats;
use GGen\Cameras;
use GGen\Cancellation;
use GGen\Caption;
use GGen\Classes;
use GGen\Detections;
use GGen\Embedding;
use GGen\Faces;
use GGen\GGen;
use GGen\GGenException;
use GGen\Image;
use GGen\Images;
use GGen\Intrinsics;
use GGen\LogRecord;
use GGen\Output;
use GGen\Poses;
use GGen\Progress;
use GGen\Raster;
use GGen\Result;
use GGen\Shots;
use GGen\Tracks;
use GGen\Trajectories;
use GGen\Transcript;
use GGen\Video;
use PHPUnit\Framework\AssertionFailedError;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class ConformanceTest extends TestCase
{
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
                    $case['params'] ?? [],
                    $case['formats'] ?? null,
                    id: $case['id'] ?? null,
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
        if (\is_int($value['$nested'] ?? null)) {
            $nested = [];
            for ($i = 1; $i < $value['$nested']; ++$i) {
                $nested = [$nested];
            }

            return $nested;
        }

        return array_map(self::resolveMedia(...), $value);
    }

    private static function attribute(mixed $actual, string $key): mixed
    {
        if (\is_array($actual)) {
            return $actual[$key] ?? null;
        }
        if (\is_object($actual) && property_exists($actual, $key)) {
            return $actual->{$key};
        }

        return null;
    }

    private function contains(mixed $actual, mixed $expected, string $path): void
    {
        if (\is_array($expected) && !array_is_list($expected)) {
            if (($expected['$type'] ?? null) === 'integer') {
                self::assertIsInt($actual, $path);

                return;
            }
            if (($expected['$type'] ?? null) === 'number') {
                self::assertTrue(\is_int($actual) || \is_float($actual), "{$path}: not a number");

                return;
            }
            self::assertNotNull($actual, $path);
            foreach ($expected as $key => $value) {
                $this->contains(self::attribute($actual, (string) $key), $value, "{$path}.{$key}");
            }

            return;
        }
        if (\is_array($expected) && \is_array($actual) && array_is_list($actual)) {
            self::assertCount(\count($expected), $actual, $path);
            foreach ($expected as $i => $value) {
                $this->contains($actual[$i], $value, "{$path}[{$i}]");
            }

            return;
        }
        self::assertEquals($expected, $actual, $path);
    }

    private static function typeOf(Output|Images $output): string
    {
        return match (true) {
            $output instanceof Images => 'images',
            $output instanceof Image => 'image',
            $output instanceof Audio => 'audio',
            $output instanceof Video => 'video',
            $output instanceof Transcript => 'transcript',
            $output instanceof Beats => 'beats',
            $output instanceof Raster => 'raster',
            $output instanceof Intrinsics => 'intrinsics',
            $output instanceof Embedding => 'embedding',
            $output instanceof Detections => 'detections',
            $output instanceof Shots => 'shots',
            $output instanceof Tracks => 'tracks',
            $output instanceof Poses => 'poses',
            $output instanceof Faces => 'faces',
            $output instanceof Caption => 'caption',
            $output instanceof Classes => 'classes',
            $output instanceof Trajectories => 'trajectories',
            $output instanceof Cameras => 'cameras',
            default => 'unknown',
        };
    }

    private function checkFile(Output $file): void
    {
        $bytes = (string) file_get_contents($file->file());
        self::assertSame($file->size, \strlen($bytes), "{$file->name}: size");
        self::assertSame($file->sha256, hash('sha256', $bytes), "{$file->name}: sha256");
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
            $expected = array_keys($expect['outputs']);
            $actual = $result->names();
            sort($expected);
            sort($actual);
            self::assertSame($expected, $actual);
            foreach ($expect['outputs'] as $name => $metadata) {
                $output = $result[$name];
                self::assertSame($metadata['type'], self::typeOf($output), "{$name}: type");
                unset($metadata['type']);
                if ($metadata !== []) {
                    $this->contains($output, $metadata, $name);
                }
                foreach ($output instanceof Images ? $output->items : [$output] as $file) {
                    $this->checkFile($file);
                }
            }
        }
        if (isset($expect['transcript'])) {
            $output = $result['transcript'];
            self::assertInstanceOf(Transcript::class, $output, 'transcript: type');
            $this->contains($output->read(), $expect['transcript'], 'transcript');
        }
        if (isset($expect['beats'])) {
            $output = $result['beats'];
            self::assertInstanceOf(Beats::class, $output, 'beats: type');
            $this->contains($output->read(), $expect['beats'], 'beats');
        }
        if (isset($expect['intrinsics'])) {
            $output = $result['intrinsics'];
            self::assertInstanceOf(Intrinsics::class, $output, 'intrinsics: type');
            $this->contains($output->read(), $expect['intrinsics'], 'intrinsics');
        }
        if (isset($expect['embedding'])) {
            $output = $result['embedding'];
            self::assertInstanceOf(Embedding::class, $output, 'embedding: type');
            $this->contains($output->read(), $expect['embedding'], 'embedding');
        }
        if (isset($expect['detections'])) {
            $output = $result['detections'];
            self::assertInstanceOf(Detections::class, $output, 'detections: type');
            $this->contains($output->read(), $expect['detections'], 'detections');
        }
        if (isset($expect['shots'])) {
            $output = $result['shots'];
            self::assertInstanceOf(Shots::class, $output, 'shots: type');
            $this->contains($output->read(), $expect['shots'], 'shots');
        }
        if (isset($expect['tracks'])) {
            $output = $result['tracks'];
            self::assertInstanceOf(Tracks::class, $output, 'tracks: type');
            $this->contains($output->read(), $expect['tracks'], 'tracks');
        }
        if (isset($expect['poses'])) {
            $output = $result['poses'];
            self::assertInstanceOf(Poses::class, $output, 'poses: type');
            $this->contains($output->read(), $expect['poses'], 'poses');
        }
        if (isset($expect['faces'])) {
            $output = $result['faces'];
            self::assertInstanceOf(Faces::class, $output, 'faces: type');
            $this->contains($output->read(), $expect['faces'], 'faces');
        }
        if (isset($expect['caption'])) {
            $output = $result['caption'];
            self::assertInstanceOf(Caption::class, $output, 'caption: type');
            $this->contains($output->read(), $expect['caption'], 'caption');
        }
        if (isset($expect['classes'])) {
            $output = $result['classes'];
            self::assertInstanceOf(Classes::class, $output, 'classes: type');
            $this->contains($output->read(), $expect['classes'], 'classes');
        }
        if (isset($expect['trajectories'])) {
            $output = $result['trajectories'];
            self::assertInstanceOf(Trajectories::class, $output, 'trajectories: type');
            $this->contains($output->read(), $expect['trajectories'], 'trajectories');
        }
        if (isset($expect['cameras'])) {
            $output = $result['cameras'];
            self::assertInstanceOf(Cameras::class, $output, 'cameras: type');
            $this->contains($output->read(), $expect['cameras'], 'cameras');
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
