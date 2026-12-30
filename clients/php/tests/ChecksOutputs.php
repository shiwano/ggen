<?php

declare(strict_types=1);

namespace GGen\Tests;

use GGen\Audio;
use GGen\Beats;
use GGen\Cameras;
use GGen\Caption;
use GGen\Classes;
use GGen\Detections;
use GGen\Embedding;
use GGen\Faces;
use GGen\Image;
use GGen\Images;
use GGen\Intrinsics;
use GGen\Output;
use GGen\Poses;
use GGen\Raster;
use GGen\Result;
use GGen\Shots;
use GGen\Tracks;
use GGen\Trajectories;
use GGen\Transcript;
use GGen\Video;

/** Matching of the expectations of the conformance cases. */
trait ChecksOutputs
{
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
     * Checks that `result` holds exactly the outputs `expected` and that each file is whole.
     *
     * @param array<string, array<string, mixed>> $expected
     */
    private function checkOutputs(Result $result, array $expected): void
    {
        $names = array_keys($expected);
        $actual = $result->names();
        sort($names);
        sort($actual);
        self::assertSame($names, $actual);
        foreach ($expected as $name => $metadata) {
            $output = $result[$name];
            self::assertSame($metadata['type'], self::typeOf($output), "{$name}: type");
            unset($metadata['type']);
            if ($metadata !== []) {
                $this->contains($output, $metadata, $name);
            }
            foreach (self::files($output) as $file) {
                $this->checkFile($file);
            }
        }
    }

    /** @return list<Output> */
    private static function files(Output|Images $output): array
    {
        return $output instanceof Images ? $output->items : [$output];
    }
}
