<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Poses as JSON. */
final class Poses extends Output
{
    /** The parsed contents of the file. */
    public function read(): PosesContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not poses");
        }

        return new PosesContent(array_values(array_map(self::pose(...), \is_array($content['poses'] ?? null) ? $content['poses'] : [])));
    }

    private static function pose(mixed $pose): Pose
    {
        $pose = \is_array($pose) ? $pose : [];

        return new Pose(
            array_values(array_map(self::keypoint(...), \is_array($pose['keypoints'] ?? null) ? $pose['keypoints'] : [])),
        );
    }

    private static function keypoint(mixed $keypoint): Keypoint
    {
        $keypoint = \is_array($keypoint) ? $keypoint : [];

        return new Keypoint(
            Json::float($keypoint, 'x') ?? 0.0,
            Json::float($keypoint, 'y') ?? 0.0,
            Json::float($keypoint, 'score') ?? 0.0,
        );
    }
}
