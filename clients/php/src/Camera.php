<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The camera that a frame of a video was taken with. */
final readonly class Camera
{
    /**
     * @param list<list<float>> $intrinsics The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
     * @param list<list<float>> $extrinsics The 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward.
     */
    public function __construct(
        public array $intrinsics,
        public array $extrinsics,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['intrinsics'] ?? null, static fn(mixed $item): array => Json::list($item, static fn(mixed $item): float => Json::toFloat($item))),
            Json::list($value['extrinsics'] ?? null, static fn(mixed $item): array => Json::list($item, static fn(mixed $item): float => Json::toFloat($item))),
        );
    }
}
