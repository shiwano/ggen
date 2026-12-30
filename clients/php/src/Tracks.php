<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Tracks` as JSON. */
final class Tracks extends Output
{
    /** The parsed contents of the file. */
    public function read(): TracksContent
    {
        return TracksContent::from($this->json());
    }
}
