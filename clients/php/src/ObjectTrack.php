<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** An object followed through a video. */
final readonly class ObjectTrack
{
    /**
     * @param string $label The name of the object's class, or the prompt that names it.
     * @param list<TrackedBox> $boxes Where the object is, by frame.
     */
    public function __construct(
        public int $id,
        public string $label,
        public array $boxes,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toInt($value['id'] ?? null),
            Json::toString($value['label'] ?? null) ?? '',
            Json::list($value['boxes'] ?? null, static fn(mixed $item): TrackedBox => TrackedBox::from(Json::toArray($item))),
        );
    }
}
