<?php

declare(strict_types=1);

namespace GGen;

/** The contents of faces. */
final readonly class FacesContent
{
    /**
     * @param list<Face> $faces the faces found, by descending score
     */
    public function __construct(
        public array $faces,
    ) {}
}
