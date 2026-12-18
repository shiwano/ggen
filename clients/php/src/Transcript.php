<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** A transcript as JSON. */
final class Transcript extends Output
{
    /** The parsed contents of the file. */
    public function read(): TranscriptContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not a transcript");
        }
        $language = $content['language'] ?? null;
        $spans = \is_array($content['spans'] ?? null) ? $content['spans'] : [];

        return new TranscriptContent(
            Json::string($content, 'text'),
            \is_string($language) ? $language : null,
            array_values(array_map(
                static fn(mixed $span): TranscriptSpan => new TranscriptSpan(
                    \is_array($span) ? Json::string($span, 'text') : '',
                    \is_array($span) ? Json::float($span, 'start') ?? 0.0 : 0.0,
                    \is_array($span) ? Json::float($span, 'end') ?? 0.0 : 0.0,
                    \is_array($span) && \is_string($span['speaker'] ?? null) ? $span['speaker'] : null,
                ),
                $spans,
            )),
        );
    }
}
