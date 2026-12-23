<?php

declare(strict_types=1);

namespace GGen;

/** The contents of shots. */
final readonly class ShotsContent
{
    /**
     * @param float      $fps   the frame rate of the video
     * @param list<Shot> $shots the shots, in order
     */
    public function __construct(
        public float $fps,
        public array $shots,
    ) {}
}
