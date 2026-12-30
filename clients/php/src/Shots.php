<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Shots` as JSON. */
final class Shots extends Output
{
    /** The parsed contents of the file. */
    public function read(): ShotsContent
    {
        return ShotsContent::from($this->json());
    }
}
