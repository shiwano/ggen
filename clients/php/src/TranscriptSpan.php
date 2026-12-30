<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

final readonly class TranscriptSpan
{
    /**
     * @param float $start Seconds from the start of the audio.
     * @param float $end Seconds from the start of the audio.
     * @param ?string $speaker The speaker's label, null when the family does not tell speakers apart.
     */
    public function __construct(
        public string $text,
        public float $start,
        public float $end,
        public ?string $speaker,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toString($value['text'] ?? null) ?? '',
            Json::toFloat($value['start'] ?? null),
            Json::toFloat($value['end'] ?? null),
            Json::toString($value['speaker'] ?? null),
        );
    }
}
