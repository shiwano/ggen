<?php

declare(strict_types=1);

namespace GGen;

/** The contents of a caption. */
final readonly class CaptionContent
{
    /**
     * @param string $text what the image or video shows, in English
     */
    public function __construct(
        public string $text,
    ) {}
}
