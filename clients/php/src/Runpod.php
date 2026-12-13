<?php

declare(strict_types=1);

namespace GGen;

/** A Runpod Pod for `GGen::open` to relay jobs to; see docs/providers/runpod.md. */
final readonly class Runpod
{
    /**
     * @param string|list<string> $gpu           the GPU IDs, such as `NVIDIA A40`, tried in order until one can be placed
     * @param string|null         $name          `--runpod-name`: the Pod is `ggen-<name>`, and a session of the same name
     *                                           reuses it; defaults to a random name
     * @param int|null            $containerDisk `--runpod-container-disk`: the GB of the Pod's container disk, which holds
     *                                           the weights; defaults to 100
     * @param int|null            $unusedTimeout `--runpod-unused-timeout`: the seconds the Pod stays once no session or job
     *                                           uses it, at least 60; defaults to 300. A reused Pod keeps the value it was
     *                                           created with
     * @param string|null         $apiKey        defaults to the `RUNPOD_API_KEY` environment variable
     */
    public function __construct(
        public string|array $gpu,
        public ?string $name = null,
        public ?int $containerDisk = null,
        public ?int $unusedTimeout = null,
        public ?string $apiKey = null,
    ) {}
}
