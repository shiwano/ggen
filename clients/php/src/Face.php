<?php

declare(strict_types=1);

namespace GGen;

/**
 * A face found in an image.
 *
 * @phpstan-import-type Box from Kinds
 */
final readonly class Face
{
    /**
     * @param Box            $box       where the face is
     * @param list<Landmark> $landmarks in order, the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner
     * @param float          $score     the score, from 0 to 1
     */
    public function __construct(
        public array $box,
        public array $landmarks,
        public float $score,
    ) {}
}
