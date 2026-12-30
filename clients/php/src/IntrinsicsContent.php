<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Intrinsics`. */
final readonly class IntrinsicsContent
{
    /** @param list<list<float>> $matrix The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5). */
    public function __construct(
        public array $matrix,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['matrix'] ?? null, static fn(mixed $item): array => Json::list($item, static fn(mixed $item): float => Json::toFloat($item))),
        );
    }
}
