<?php

declare(strict_types=1);

namespace GGen;

/** The audio track of a video. */
final readonly class AudioTrack
{
    public function __construct(
        public int $sampleRate,
        public int $channels,
    ) {}
}
