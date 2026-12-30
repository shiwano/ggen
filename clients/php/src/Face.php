<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/**
 * A face found in an image.
 *
 * @phpstan-import-type Box from Kinds
 */
final readonly class Face
{
    /**
     * @param Box $box
     * @param list<Landmark> $landmarks The five of the face, in order: the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner.
     * @param float $score From 0 to 1.
     */
    public function __construct(
        public array $box,
        public array $landmarks,
        public float $score,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::box($value['box'] ?? null),
            Json::list($value['landmarks'] ?? null, static fn(mixed $item): Landmark => Landmark::from(Json::toArray($item))),
            Json::toFloat($value['score'] ?? null),
        );
    }
}
