<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Cameras`. */
final readonly class CamerasContent
{
    /**
     * @param float $fps The frame rate of the video.
     * @param list<Camera> $cameras One for each frame.
     */
    public function __construct(
        public float $fps,
        public array $cameras,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toFloat($value['fps'] ?? null),
            Json::list($value['cameras'] ?? null, static fn(mixed $item): Camera => Camera::from(Json::toArray($item))),
        );
    }
}
