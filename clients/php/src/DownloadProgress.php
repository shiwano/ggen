<?php

declare(strict_types=1);

namespace GGen;

final readonly class DownloadProgress
{
    public function __construct(
        public string $backend,
        public int $completed,
        public int $total,
    ) {}
}
