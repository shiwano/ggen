<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** How likely a class is. */
final readonly class ClassScore
{
    /**
     * @param string $label The name of the class.
     * @param float $score From 0 to 1. Those of all classes add up to 1.
     */
    public function __construct(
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
            Json::toString($value['label'] ?? null) ?? '',
            Json::toFloat($value['score'] ?? null),
        );
    }
}
