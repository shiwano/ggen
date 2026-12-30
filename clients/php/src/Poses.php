<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Poses` as JSON. */
final class Poses extends Output
{
    /** The parsed contents of the file. */
    public function read(): PosesContent
    {
        return PosesContent::from($this->json());
    }
}
