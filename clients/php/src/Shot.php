<?php

declare(strict_types=1);

namespace GGen;

/** The frames [start, end) of a video. */
final readonly class Shot
{
    public function __construct(
        public int $start,
        public int $end,
    ) {}
}
