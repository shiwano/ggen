<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Beats`. */
final readonly class BeatsContent
{
    /**
     * @param list<float> $beats Each beat's time in seconds from the start of the audio, in order.
     * @param list<float> $downbeats The beats that start a bar, in order.
     */
    public function __construct(
        public array $beats,
        public array $downbeats,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['beats'] ?? null, static fn(mixed $item): float => Json::toFloat($item)),
            Json::list($value['downbeats'] ?? null, static fn(mixed $item): float => Json::toFloat($item)),
        );
    }
}
