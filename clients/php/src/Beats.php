<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Beats as JSON. */
final class Beats extends Output
{
    /** The parsed contents of the file. */
    public function read(): BeatsContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not beats");
        }

        return new BeatsContent(self::times($content, 'beats'), self::times($content, 'downbeats'));
    }

    /**
     * @param array<mixed> $content
     *
     * @return list<float>
     */
    private static function times(array $content, string $key): array
    {
        $times = \is_array($content[$key] ?? null) ? $content[$key] : [];

        return array_values(array_map(
            static fn(mixed $time): float => \is_int($time) || \is_float($time) ? (float) $time : 0.0,
            $times,
        ));
    }
}
