<?php

declare(strict_types=1);

namespace GGen;

/**
 * `status` and the `progress` of its stage joined. `queuePosition` is set while queued;
 * `stage`, `completed` and `total` while running.
 */
final readonly class Progress
{
    public function __construct(
        public string $status,
        public ?int $queuePosition = null,
        public ?string $stage = null,
        public ?int $completed = null,
        public ?int $total = null,
    ) {}
}
