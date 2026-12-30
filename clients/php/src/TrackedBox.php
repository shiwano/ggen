<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/**
 * Where an object is in a frame of a video.
 *
 * @phpstan-import-type Box from Kinds
 */
final readonly class TrackedBox
{
    /**
     * @param int $frame 0-based.
     * @param float $score From 0 to 1.
     * @param Box $box
     */
    public function __construct(
        public int $frame,
        public float $score,
        public array $box,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toInt($value['frame'] ?? null),
            Json::toFloat($value['score'] ?? null),
            Json::box($value['box'] ?? null),
        );
    }
}
