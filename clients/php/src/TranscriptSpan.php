<?php

declare(strict_types=1);

namespace GGen;

/** A part of a transcript, timed in seconds from the start of the audio. */
final readonly class TranscriptSpan
{
    public function __construct(
        public string $text,
        public float $start,
        public float $end,
    ) {}
}
