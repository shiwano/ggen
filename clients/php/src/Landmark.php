<?php

declare(strict_types=1);

namespace GGen;

/** A point of a face. */
final readonly class Landmark
{
    /**
     * @param float $x the distance from the left edge of the image in pixels
     * @param float $y the distance from the top edge of the image in pixels
     */
    public function __construct(
        public float $x,
        public float $y,
    ) {}
}
