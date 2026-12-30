<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Classes`. */
final readonly class ClassesContent
{
    /** @param list<ClassScore> $classes Every class of the model, by descending score. */
    public function __construct(
        public array $classes,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['classes'] ?? null, static fn(mixed $item): ClassScore => ClassScore::from(Json::toArray($item))),
        );
    }
}
