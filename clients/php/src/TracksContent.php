<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Tracks`. */
final readonly class TracksContent
{
    /**
     * @param float $fps The frame rate of the video.
     * @param list<ObjectTrack> $tracks The objects, by `id`.
     */
    public function __construct(
        public float $fps,
        public array $tracks,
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
            Json::list($value['tracks'] ?? null, static fn(mixed $item): ObjectTrack => ObjectTrack::from(Json::toArray($item))),
        );
    }
}
