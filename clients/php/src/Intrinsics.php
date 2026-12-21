<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Camera intrinsics as JSON. */
final class Intrinsics extends Output
{
    /** The parsed contents of the file. */
    public function read(): IntrinsicsContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not intrinsics");
        }
        $matrix = \is_array($content['matrix'] ?? null) ? $content['matrix'] : [];

        return new IntrinsicsContent(array_values(array_map(
            static fn(mixed $row): array => array_values(array_map(
                static fn(mixed $value): float => \is_int($value) || \is_float($value) ? (float) $value : 0.0,
                \is_array($row) ? $row : [],
            )),
            $matrix,
        )));
    }
}
