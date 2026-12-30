<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Poses`. */
final readonly class PosesContent
{
    /** @param list<Pose> $poses The people, in the order of `boxes`. */
    public function __construct(
        public array $poses,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['poses'] ?? null, static fn(mixed $item): Pose => Pose::from(Json::toArray($item))),
        );
    }
}
