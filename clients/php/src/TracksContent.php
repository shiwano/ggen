<?php

declare(strict_types=1);

namespace GGen;

/** The contents of tracks. */
final readonly class TracksContent
{
    /**
     * @param float             $fps    the frame rate of the video
     * @param list<ObjectTrack> $tracks the objects, by `id`
     */
    public function __construct(
        public float $fps,
        public array $tracks,
    ) {}
}
