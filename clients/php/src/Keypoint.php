<?php

declare(strict_types=1);

namespace GGen;

/** A point of a body. */
final readonly class Keypoint
{
    /**
     * @param float $x     the distance from the left edge of the image in pixels
     * @param float $y     the distance from the top edge of the image in pixels
     * @param float $score the score; at 0 or below, the point has no meaning
     */
    public function __construct(
        public float $x,
        public float $y,
        public float $score,
    ) {}
}
