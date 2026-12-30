<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** Where a point is in a frame of a video. */
final readonly class TrackedPoint
{
    /**
     * @param float $x In pixels from the left edge of the frame, which it can lie outside of.
     * @param float $y In pixels from the top edge of the frame, which it can lie outside of.
     * @param bool $visible Whether the point is in sight. Where it is not, its place is a guess.
     */
    public function __construct(
        public float $x,
        public float $y,
        public bool $visible,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toFloat($value['x'] ?? null),
            Json::toFloat($value['y'] ?? null),
            ($value['visible'] ?? null) === true,
        );
    }
}
