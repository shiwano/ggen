<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Detections`. */
final readonly class DetectionsContent
{
    /** @param list<Detection> $detections The objects found, by descending score. */
    public function __construct(
        public array $detections,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['detections'] ?? null, static fn(mixed $item): Detection => Detection::from(Json::toArray($item))),
        );
    }
}
