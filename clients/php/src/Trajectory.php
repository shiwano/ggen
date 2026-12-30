<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** Where a point goes through a video. */
final readonly class Trajectory
{
    /** @param list<TrackedPoint> $positions One for each frame. */
    public function __construct(
        public array $positions,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['positions'] ?? null, static fn(mixed $item): TrackedPoint => TrackedPoint::from(Json::toArray($item))),
        );
    }
}
