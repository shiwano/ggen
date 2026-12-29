<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Cameras as JSON. */
final class Cameras extends Output
{
    /** The parsed contents of the file. */
    public function read(): CamerasContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not cameras");
        }

        return new CamerasContent(
            Json::float($content, 'fps') ?? 0.0,
            array_values(array_map(self::camera(...), \is_array($content['cameras'] ?? null) ? $content['cameras'] : [])),
        );
    }

    private static function camera(mixed $camera): Camera
    {
        $camera = \is_array($camera) ? $camera : [];

        return new Camera(self::matrix($camera['intrinsics'] ?? null), self::matrix($camera['extrinsics'] ?? null));
    }

    /** @return list<list<float>> */
    private static function matrix(mixed $matrix): array
    {
        return array_values(array_map(
            static fn(mixed $row): array => array_values(array_map(
                static fn(mixed $value): float => \is_int($value) || \is_float($value) ? (float) $value : 0.0,
                \is_array($row) ? $row : [],
            )),
            \is_array($matrix) ? $matrix : [],
        ));
    }
}
