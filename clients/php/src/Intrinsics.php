<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Intrinsics` as JSON. */
final class Intrinsics extends Output
{
    /** The parsed contents of the file. */
    public function read(): IntrinsicsContent
    {
        return IntrinsicsContent::from($this->json());
    }
}
