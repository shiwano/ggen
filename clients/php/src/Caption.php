<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Caption` as JSON. */
final class Caption extends Output
{
    /** The parsed contents of the file. */
    public function read(): CaptionContent
    {
        return CaptionContent::from($this->json());
    }
}
