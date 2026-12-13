<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/**
 * The start of a Runpod session before its server answers. `status` is `creating` the Pod, `starting`
 * its container or `waiting` for its server; `elapsedMs` counts from the start of the session.
 */
final readonly class Provision
{
    public function __construct(
        public string $name,
        public string $status,
        public int $elapsedMs,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $message
     */
    public static function from(array $message): self
    {
        return new self(Json::string($message, 'name'), Json::string($message, 'status'), Json::int($message, 'elapsedMs') ?? 0);
    }
}
