<?php

declare(strict_types=1);

namespace GGen;

/**
 * The `status` of a job. `queuePosition` is set while queued; `fraction` is the progress of
 * `status` from 0 to 1, or null while unknown.
 */
final readonly class Progress
{
    public function __construct(
        public string $status,
        public ?int $queuePosition = null,
        public ?float $fraction = null,
    ) {}
}
