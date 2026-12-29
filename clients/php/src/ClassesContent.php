<?php

declare(strict_types=1);

namespace GGen;

/** The contents of classes. */
final readonly class ClassesContent
{
    /**
     * @param list<ClassScore> $classes every class of the model, by descending score
     */
    public function __construct(
        public array $classes,
    ) {}
}
