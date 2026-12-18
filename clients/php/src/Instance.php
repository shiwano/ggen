<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/**
 * An instance a session started on a GPU cloud, as `ggen instances list` gives it. `id` is the
 * provider's, `name` the session's, such as `Runpod::$name`; `jobs` counts queued and running jobs,
 * or is null when its server does not answer; `url` is the URL of its server, for opening a session
 * with `url`.
 */
final readonly class Instance
{
    public function __construct(
        public string $provider,
        public string $id,
        public string $name,
        public string $gpu,
        public string $status,
        public string $createdAt,
        public string $url,
        public ?int $jobs,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $instance
     */
    public static function from(array $instance): self
    {
        return new self(
            Json::string($instance, 'provider'),
            Json::string($instance, 'id'),
            Json::string($instance, 'name'),
            Json::string($instance, 'gpu'),
            Json::string($instance, 'status'),
            Json::string($instance, 'createdAt'),
            Json::string($instance, 'url'),
            Json::int($instance, 'jobs'),
        );
    }
}
