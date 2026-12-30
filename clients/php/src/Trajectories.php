<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

/** `Trajectories` as JSON. */
final class Trajectories extends Output
{
    /** The parsed contents of the file. */
    public function read(): TrajectoriesContent
    {
        return TrajectoriesContent::from($this->json());
    }
}
