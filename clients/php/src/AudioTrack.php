<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The `audio` of `Video`. */
final readonly class AudioTrack
{
    public function __construct(
        public int $sampleRate,
        public int $channels,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toInt($value['sampleRate'] ?? null),
            Json::toInt($value['channels'] ?? null),
        );
    }
}
