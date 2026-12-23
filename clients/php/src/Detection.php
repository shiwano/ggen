<?php

declare(strict_types=1);

namespace GGen;

/**
 * An object found in an image.
 *
 * @phpstan-import-type Box from Kinds
 */
final readonly class Detection
{
    /**
     * @param Box    $box   the region [x0, x1) × [y0, y1), in pixels
     * @param string $label the name of the object's class
     * @param float  $score from 0 to 1
     */
    public function __construct(
        public array $box,
        public string $label,
        public float $score,
    ) {}
}
