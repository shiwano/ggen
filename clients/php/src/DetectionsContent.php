<?php

declare(strict_types=1);

namespace GGen;

/** The contents of detections. */
final readonly class DetectionsContent
{
    /** @param list<Detection> $detections the objects found, by descending score */
    public function __construct(
        public array $detections,
    ) {}
}
