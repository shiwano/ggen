<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Detections as JSON. */
final class Detections extends Output
{
    /** The parsed contents of the file. */
    public function read(): DetectionsContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not detections");
        }
        $detections = \is_array($content['detections'] ?? null) ? $content['detections'] : [];

        return new DetectionsContent(array_values(array_map(
            static function (mixed $detection): Detection {
                $detection = \is_array($detection) ? $detection : [];
                $box = \is_array($detection['box'] ?? null) ? $detection['box'] : [];

                return new Detection(
                    [
                        'x0' => Json::int($box, 'x0') ?? 0,
                        'y0' => Json::int($box, 'y0') ?? 0,
                        'x1' => Json::int($box, 'x1') ?? 0,
                        'y1' => Json::int($box, 'y1') ?? 0,
                    ],
                    Json::string($detection, 'label'),
                    Json::float($detection, 'score') ?? 0.0,
                );
            },
            $detections,
        )));
    }
}
