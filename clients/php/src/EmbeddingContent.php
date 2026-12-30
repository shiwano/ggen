<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Embedding`. */
final readonly class EmbeddingContent
{
    /** @param list<float> $vector Unit length: the dot product of two vectors is their cosine similarity. */
    public function __construct(
        public array $vector,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::list($value['vector'] ?? null, static fn(mixed $item): float => Json::toFloat($item)),
        );
    }
}
