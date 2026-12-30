<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Cameras` as JSON. */
final class Cameras extends Output
{
    /** The parsed contents of the file. */
    public function read(): CamerasContent
    {
        return CamerasContent::from($this->json());
    }
}
