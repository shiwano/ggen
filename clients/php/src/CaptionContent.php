<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;

/** The contents of `Caption`. */
final readonly class CaptionContent
{
    /** @param string $text What the image or video shows, in English. */
    public function __construct(
        public string $text,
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
        );
    }
}
