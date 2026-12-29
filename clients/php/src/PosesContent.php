<?php

declare(strict_types=1);

namespace GGen;

/** The contents of poses. */
final readonly class PosesContent
{
    /**
     * @param list<Pose> $poses the people, in the order of the boxes given
     */
    public function __construct(
        public array $poses,
    ) {}
}
