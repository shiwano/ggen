<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** @phpstan-import-type Box from Kinds */
final readonly class Detection
{
    /**
     * @param Box $box
     * @param string $label The name of the object's class, or the prompt that names it.
     * @param float $score From 0 to 1.
     */
    public function __construct(
        public array $box,
        public string $label,
        public float $score,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::box($value['box'] ?? null),
            Json::toString($value['label'] ?? null) ?? '',
            Json::toFloat($value['score'] ?? null),
        );
    }
}
