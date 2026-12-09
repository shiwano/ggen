<?php

declare(strict_types=1);

namespace GGen\Internal;

use GGen\GGenException;

/** @internal */
final class Json
{
    /** @param array<mixed> $object */
    public static function string(array $object, string $key): string
    {
        $value = $object[$key] ?? null;

        return \is_string($value) ? $value : '';
    }

    /** @param array<mixed> $object */
    public static function int(array $object, string $key): ?int
    {
        $value = $object[$key] ?? null;

        return \is_int($value) ? $value : null;
    }

    /** @param array<mixed> $object */
    public static function float(array $object, string $key): ?float
    {
        $value = $object[$key] ?? null;

        return \is_int($value) || \is_float($value) ? (float) $value : null;
    }

    /** @param array<mixed> $object */
    public static function number(array $object, string $key): int|float
    {
        $value = $object[$key] ?? null;

        return \is_int($value) || \is_float($value) ? $value : 0;
    }

    /** One line of JSON. */
    public static function encode(mixed $value): string
    {
        try {
            return json_encode(
                $value,
                \JSON_THROW_ON_ERROR | \JSON_UNESCAPED_SLASHES | \JSON_UNESCAPED_UNICODE | \JSON_PRESERVE_ZERO_FRACTION,
            );
        } catch (\JsonException $e) {
            throw new GGenException('INPUT_INVALID', "the request is not JSON: {$e->getMessage()}", previous: $e);
        }
    }

    /** @return array<mixed>|null */
    public static function decode(string $text): ?array
    {
        try {
            $value = json_decode($text, true, 512, \JSON_THROW_ON_ERROR);
        } catch (\JsonException) {
            return null;
        }

        return \is_array($value) ? $value : null;
    }

    /** `value` with an empty array as `{}`. */
    public static function object(mixed $value): mixed
    {
        return $value === [] ? new \stdClass() : $value;
    }
}
