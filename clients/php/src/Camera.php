<?php

declare(strict_types=1);

namespace GGen;

/** The camera that a frame of a video was taken with. */
final readonly class Camera
{
    /**
     * @param list<list<float>> $intrinsics the 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5)
     * @param list<list<float>> $extrinsics the 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward
     */
    public function __construct(
        public array $intrinsics,
        public array $extrinsics,
    ) {}
}
