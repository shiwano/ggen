<?php

declare(strict_types=1);

namespace GGen;

/** The contents of camera intrinsics. */
final readonly class IntrinsicsContent
{
    /**
     * @param list<list<float>> $matrix the 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5)
     */
    public function __construct(
        public array $matrix,
    ) {}
}
