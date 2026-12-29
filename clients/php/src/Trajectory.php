<?php

declare(strict_types=1);

namespace GGen;

/** Where a point goes through a video. */
final readonly class Trajectory
{
    /**
     * @param list<TrackedPoint> $positions one for each frame
     */
    public function __construct(
        public array $positions,
    ) {}
}
