<?php

declare(strict_types=1);

namespace GGen;

/** Where a point is in a frame of a video. */
final readonly class TrackedPoint
{
    /**
     * @param float $x       the distance from the left edge of the frame in pixels
     * @param float $y       the distance from the top edge of the frame in pixels
     * @param bool  $visible whether the point is in sight; where it is not, its place is a guess
     */
    public function __construct(
        public float $x,
        public float $y,
        public bool $visible,
    ) {}
}
