<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Transcript`. */
final readonly class TranscriptContent
{
    /**
     * @param ?string $language The language's code, null when no speech was heard or the family did not identify it.
     * @param list<TranscriptSpan> $spans The transcript's parts in order, each a word, a character, a tokenizer piece or a speaker's turn by the family and the language.
     */
    public function __construct(
        public string $text,
        public ?string $language,
        public array $spans,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $value
     */
    public static function from(array $value): self
    {
        return new self(
            Json::toString($value['text'] ?? null) ?? '',
            Json::toString($value['language'] ?? null),
            Json::list($value['spans'] ?? null, static fn(mixed $item): TranscriptSpan => TranscriptSpan::from(Json::toArray($item))),
        );
    }
}
