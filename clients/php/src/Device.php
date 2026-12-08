<?php

declare(strict_types=1);

namespace GGen;

/** A device of a backend, as `ggen devices` lists it. `memoryTotal` is in bytes. */
final readonly class Device
{
    public function __construct(
        public string $backend,
        public int $index,
        public string $name,
        public ?int $memoryTotal,
    ) {}
}
