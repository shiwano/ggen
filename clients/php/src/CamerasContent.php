<?php

declare(strict_types=1);

namespace GGen;

/** The contents of cameras. */
final readonly class CamerasContent
{
    /**
     * @param float        $fps     the frame rate of the video
     * @param list<Camera> $cameras one for each frame
     */
    public function __construct(
        public float $fps,
        public array $cameras,
    ) {}
}
