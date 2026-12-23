<?php

declare(strict_types=1);

namespace GGen;

/**
 * Where an object is in a frame of a video.
 *
 * @phpstan-import-type Box from Kinds
 */
final readonly class TrackedBox
{
    /**
     * @param int   $frame the 0-based frame
     * @param float $score from 0 to 1
     * @param Box   $box   the region [x0, x1) × [y0, y1), in pixels
     */
    public function __construct(
        public int $frame,
        public float $score,
        public array $box,
    ) {}
}
