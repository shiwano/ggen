<?php

declare(strict_types=1);

namespace GGen;

/** The contents of beats, each time in seconds from the start of the audio. */
final readonly class BeatsContent
{
    /**
     * @param list<float> $beats     each beat's time, in order
     * @param list<float> $downbeats the beats that start a bar, in order
     */
    public function __construct(
        public array $beats,
        public array $downbeats,
    ) {}
}
