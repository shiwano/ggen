<?php

declare(strict_types=1);

namespace GGen;

/** The contents of trajectories. */
final readonly class TrajectoriesContent
{
    /**
     * @param float            $fps          the frame rate of the video
     * @param list<Trajectory> $trajectories one for each point given, in its order
     */
    public function __construct(
        public float $fps,
        public array $trajectories,
    ) {}
}
