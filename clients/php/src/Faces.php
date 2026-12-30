<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Faces` as JSON. */
final class Faces extends Output
{
    /** The parsed contents of the file. */
    public function read(): FacesContent
    {
        return FacesContent::from($this->json());
    }
}
