<?php

declare(strict_types=1);

namespace GGen;

/** The contents of an embedding. */
final readonly class EmbeddingContent
{
    /**
     * @param list<float> $vector unit length: the dot product of two vectors is their cosine similarity
     */
    public function __construct(
        public array $vector,
    ) {}
}
