<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Faces as JSON. */
final class Faces extends Output
{
    /** The parsed contents of the file. */
    public function read(): FacesContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not faces");
        }

        return new FacesContent(array_values(array_map(self::face(...), \is_array($content['faces'] ?? null) ? $content['faces'] : [])));
    }

    private static function face(mixed $face): Face
    {
        $face = \is_array($face) ? $face : [];
        $box = \is_array($face['box'] ?? null) ? $face['box'] : [];

        return new Face(
            [
                'x0' => Json::int($box, 'x0') ?? 0,
                'y0' => Json::int($box, 'y0') ?? 0,
                'x1' => Json::int($box, 'x1') ?? 0,
                'y1' => Json::int($box, 'y1') ?? 0,
            ],
            array_values(array_map(self::landmark(...), \is_array($face['landmarks'] ?? null) ? $face['landmarks'] : [])),
            Json::float($face, 'score') ?? 0.0,
        );
    }

    private static function landmark(mixed $landmark): Landmark
    {
        $landmark = \is_array($landmark) ? $landmark : [];

        return new Landmark(Json::float($landmark, 'x') ?? 0.0, Json::float($landmark, 'y') ?? 0.0);
    }
}
