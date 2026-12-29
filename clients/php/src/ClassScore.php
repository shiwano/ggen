<?php

declare(strict_types=1);

namespace GGen;

/** How likely a class is. */
final readonly class ClassScore
{
    /**
     * @param string $label the name of the class
     * @param float  $score the score, from 0 to 1; those of all classes add up to 1
     */
    public function __construct(
        public string $label,
        public float $score,
    ) {}
}
