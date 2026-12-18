<?php

declare(strict_types=1);

namespace GGen;

/**
 * A part of a transcript, timed in seconds from the start of the audio. `speaker` is null when the
 * family does not tell speakers apart.
 */
final readonly class TranscriptSpan
{
    public function __construct(
        public string $text,
        public float $start,
        public float $end,
        public ?string $speaker,
    ) {}
}
