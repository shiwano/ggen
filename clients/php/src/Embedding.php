<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Embedding` as JSON. */
final class Embedding extends Output
{
    /** The parsed contents of the file. */
    public function read(): EmbeddingContent
    {
        return EmbeddingContent::from($this->json());
    }
}
