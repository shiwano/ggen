<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** A person in an image. */
final readonly class Pose
{
    /** @param list<Keypoint> $keypoints The 133 keypoints of COCO-WholeBody in its order: 17 of the body from the nose down, 6 of the feet, 68 of the face, 21 of the left hand and 21 of the right. */
    public function __construct(
        public array $keypoints,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['keypoints'] ?? null, static fn(mixed $item): Keypoint => Keypoint::from(Json::toArray($item))),
        );
    }
}
