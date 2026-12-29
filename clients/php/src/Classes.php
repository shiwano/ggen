<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Classes as JSON. */
final class Classes extends Output
{
    /** The parsed contents of the file. */
    public function read(): ClassesContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not classes");
        }

        return new ClassesContent(array_values(array_map(self::score(...), \is_array($content['classes'] ?? null) ? $content['classes'] : [])));
    }

    private static function score(mixed $score): ClassScore
    {
        $score = \is_array($score) ? $score : [];

        return new ClassScore(Json::string($score, 'label'), Json::float($score, 'score') ?? 0.0);
    }
}
