<?php

declare(strict_types=1);

namespace GGen\Internal;

/**
 * Where `save` moved each session file, and the file's identity there, so a resubmitted job's
 * outputs point to it.
 *
 * @internal
 */
final class Moves
{
    /** @var array<string, array{path: string, dev: int, ino: int}> */
    private array $moves = [];

    /** @return array{path: string, dev: int, ino: int}|null */
    public function get(string $origin): ?array
    {
        return $this->moves[$origin] ?? null;
    }

    public function set(string $origin, string $path, int $dev, int $ino): void
    {
        $this->moves[$origin] = ['path' => $path, 'dev' => $dev, 'ino' => $ino];
    }
}
