<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Beats` as JSON. */
final class Beats extends Output
{
    /** The parsed contents of the file. */
    public function read(): BeatsContent
    {
        return BeatsContent::from($this->json());
    }
}
