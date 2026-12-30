<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Trajectories`. */
final readonly class TrajectoriesContent
{
    /**
     * @param float $fps The frame rate of the video.
     * @param list<Trajectory> $trajectories One for each of `points`, in its order.
     */
    public function __construct(
        public float $fps,
        public array $trajectories,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toFloat($value['fps'] ?? null),
            Json::list($value['trajectories'] ?? null, static fn(mixed $item): Trajectory => Trajectory::from(Json::toArray($item))),
        );
    }
}
