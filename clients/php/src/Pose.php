<?php

declare(strict_types=1);

namespace GGen;

/** A person in an image. */
final readonly class Pose
{
    /**
     * @param list<Keypoint> $keypoints the 133 keypoints of COCO-WholeBody in its order
     */
    public function __construct(
        public array $keypoints,
    ) {}
}
