<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Shots`. */
final readonly class ShotsContent
{
    /**
     * @param float $fps The frame rate of the video.
     * @param list<Shot> $shots The shots, in order.
     */
    public function __construct(
        public float $fps,
        public array $shots,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toFloat($value['fps'] ?? null),
            Json::list($value['shots'] ?? null, static fn(mixed $item): Shot => Shot::from(Json::toArray($item))),
        );
    }
}
