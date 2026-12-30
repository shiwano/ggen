<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** A `Transcript` as JSON. */
final class Transcript extends Output
{
    /** The parsed contents of the file. */
    public function read(): TranscriptContent
    {
        return TranscriptContent::from($this->json());
    }
}
