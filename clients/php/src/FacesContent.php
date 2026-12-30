<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Faces`. */
final readonly class FacesContent
{
    /** @param list<Face> $faces The faces found, by descending score. */
    public function __construct(
        public array $faces,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['faces'] ?? null, static fn(mixed $item): Face => Face::from(Json::toArray($item))),
        );
    }
}
