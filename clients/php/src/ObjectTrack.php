<?php

declare(strict_types=1);

namespace GGen;

/** An object followed through a video. */
final readonly class ObjectTrack
{
    /**
     * @param int              $id    the number of the object, from 1
     * @param string           $label the name of the object's class
     * @param list<TrackedBox> $boxes where the object is, by frame
     */
    public function __construct(
        public int $id,
        public string $label,
        public array $boxes,
    ) {}
}
