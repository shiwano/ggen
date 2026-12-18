<?php

declare(strict_types=1);

namespace GGen;

/** The contents of a transcript. */
final readonly class TranscriptContent
{
    /**
     * @param ?string              $language the language's code, null when no speech was heard
     * @param list<TranscriptSpan> $spans    in order, each a word, a character, a tokenizer piece or a speaker's turn by the family and the language
     */
    public function __construct(
        public string $text,
        public ?string $language,
        public array $spans,
    ) {}
}
