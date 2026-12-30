<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Detections` as JSON. */
final class Detections extends Output
{
    /** The parsed contents of the file. */
    public function read(): DetectionsContent
    {
        return DetectionsContent::from($this->json());
    }
}
