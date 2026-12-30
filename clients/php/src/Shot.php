<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The frames [start, end) of a video. */
final readonly class Shot
{
    public function __construct(
        public int $start,
        public int $end,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toInt($value['start'] ?? null),
            Json::toInt($value['end'] ?? null),
        );
    }
}
