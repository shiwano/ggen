<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** A point of a face. */
final readonly class Landmark
{
    /**
     * @param float $x In pixels from the left edge of the image, which it can lie outside of.
     * @param float $y In pixels from the top edge of the image, which it can lie outside of.
     */
    public function __construct(
        public float $x,
        public float $y,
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
        );
    }
}
