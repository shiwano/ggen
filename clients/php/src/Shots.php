<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Shots as JSON. */
final class Shots extends Output
{
    /** The parsed contents of the file. */
    public function read(): ShotsContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not shots");
        }
        $shots = \is_array($content['shots'] ?? null) ? $content['shots'] : [];

        return new ShotsContent(
            Json::float($content, 'fps') ?? 0.0,
            array_values(array_map(
                static function (mixed $shot): Shot {
                    $shot = \is_array($shot) ? $shot : [];

                    return new Shot(Json::int($shot, 'start') ?? 0, Json::int($shot, 'end') ?? 0);
                },
                $shots,
            )),
        );
    }
}
