<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Classes` as JSON. */
final class Classes extends Output
{
    /** The parsed contents of the file. */
    public function read(): ClassesContent
    {
        return ClassesContent::from($this->json());
    }
}
