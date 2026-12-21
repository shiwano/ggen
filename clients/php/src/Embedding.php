<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** An embedding as JSON. */
final class Embedding extends Output
{
    /** The parsed contents of the file. */
    public function read(): EmbeddingContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not an embedding");
        }
        $vector = \is_array($content['vector'] ?? null) ? $content['vector'] : [];

        return new EmbeddingContent(array_values(array_map(
            static fn(mixed $value): float => \is_int($value) || \is_float($value) ? (float) $value : 0.0,
            $vector,
        )));
    }
}
