<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Tracks as JSON. */
final class Tracks extends Output
{
    /** The parsed contents of the file. */
    public function read(): TracksContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not tracks");
        }
        $tracks = \is_array($content['tracks'] ?? null) ? $content['tracks'] : [];

        return new TracksContent(
            Json::float($content, 'fps') ?? 0.0,
            array_values(array_map(
                static function (mixed $track): ObjectTrack {
                    $track = \is_array($track) ? $track : [];
                    $boxes = \is_array($track['boxes'] ?? null) ? $track['boxes'] : [];

                    return new ObjectTrack(
                        Json::int($track, 'id') ?? 0,
                        Json::string($track, 'label'),
                        array_values(array_map(self::box(...), $boxes)),
                    );
                },
                $tracks,
            )),
        );
    }

    private static function box(mixed $tracked): TrackedBox
    {
        $tracked = \is_array($tracked) ? $tracked : [];
        $box = \is_array($tracked['box'] ?? null) ? $tracked['box'] : [];

        return new TrackedBox(
            Json::int($tracked, 'frame') ?? 0,
            Json::float($tracked, 'score') ?? 0.0,
            [
                'x0' => Json::int($box, 'x0') ?? 0,
                'y0' => Json::int($box, 'y0') ?? 0,
                'x1' => Json::int($box, 'x1') ?? 0,
                'y1' => Json::int($box, 'y1') ?? 0,
            ],
        );
    }
}
