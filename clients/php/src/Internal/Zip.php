<?php

declare(strict_types=1);

namespace GGen\Internal;

/** @internal */
final class Zip
{
    private const CHUNK = 1 << 16;

    public static function extract(string $archive, string $dest): void
    {
        $file = @fopen($archive, 'rb');
        if ($file === false) {
            throw new \RuntimeException("{$archive}: " . Paths::lastError('cannot open the archive'));
        }
        try {
            foreach (self::entries($file, $archive) as [$name, $method, $compressed, $mode, $local]) {
                $parts = explode('/', $name);
                foreach ($parts as $part) {
                    if ($part === '..' || str_contains($part, ':')) {
                        throw new \RuntimeException("{$archive}: unsafe entry {$name}");
                    }
                }
                if (str_contains($name, '\\') || str_starts_with($name, '/')) {
                    throw new \RuntimeException("{$archive}: unsafe entry {$name}");
                }
                $target = Paths::join($dest, ...array_values(array_filter($parts, static fn(string $p): bool => $p !== '')));
                if (str_ends_with($name, '/')) {
                    Paths::mkdir($target);
                    continue;
                }
                if ($compressed > 0 && $method !== 0 && $method !== 8) {
                    throw new \RuntimeException("{$archive}: {$name}: compression method {$method}");
                }
                Paths::mkdir(\dirname($target));
                fseek($file, $local);
                $header = self::read($file, 30, $archive);
                $data = $local + 30 + self::u16($header, 26) + self::u16($header, 28);
                $out = @fopen($target, 'wb');
                if ($out === false) {
                    throw new \RuntimeException("{$target}: " . Paths::lastError('cannot create the file'));
                }
                try {
                    if ($compressed > 0) {
                        fseek($file, $data);
                        if ($method === 8) {
                            self::inflate($file, $out, $compressed, $archive);
                        } else {
                            self::copy($file, $out, $compressed, $archive);
                        }
                    }
                } finally {
                    fclose($out);
                }
                if ($mode !== 0 && !Paths::windows()) {
                    chmod($target, $mode);
                }
            }
        } finally {
            fclose($file);
        }
    }

    /**
     * @param resource $file
     *
     * @return \Generator<int, array{string, int, int, int, int}>
     */
    private static function entries($file, string $archive): \Generator
    {
        $stat = fstat($file);
        $size = $stat === false ? 0 : $stat['size'];
        $tailLength = min($size, 65_557);
        if ($tailLength < 22) {
            throw new \RuntimeException("{$archive}: not a zip archive");
        }
        fseek($file, $size - $tailLength);
        $tail = self::read($file, $tailLength, $archive);
        $end = strrpos(substr($tail, 0, $tailLength - 18), "PK\x05\x06");
        if ($end === false) {
            throw new \RuntimeException("{$archive}: not a zip archive");
        }
        $count = self::u16($tail, $end + 10);
        $length = self::u32($tail, $end + 12);
        $offset = self::u32($tail, $end + 16);
        if ($count === 0xFFFF || $length === 0xFFFFFFFF || $offset === 0xFFFFFFFF) {
            throw new \RuntimeException("{$archive}: ZIP64 is not supported");
        }
        fseek($file, $offset);
        $directory = self::read($file, $length, $archive);
        $at = 0;
        for ($i = 0; $i < $count; ++$i) {
            if ($at + 46 > \strlen($directory) || self::u32($directory, $at) !== 0x02014B50) {
                throw new \RuntimeException("{$archive}: broken central directory");
            }
            $method = self::u16($directory, $at + 10);
            $compressed = self::u32($directory, $at + 20);
            $nameLength = self::u16($directory, $at + 28);
            $skip = $nameLength + self::u16($directory, $at + 30) + self::u16($directory, $at + 32);
            $mode = (self::u32($directory, $at + 38) >> 16) & 0o777;
            $local = self::u32($directory, $at + 42);
            if ($at + 46 + $nameLength > \strlen($directory)) {
                throw new \RuntimeException("{$archive}: broken central directory");
            }
            $name = substr($directory, $at + 46, $nameLength);
            $at += 46 + $skip;
            yield [$name, $method, $compressed, $mode, $local];
        }
    }

    private static function u16(string $data, int $at): int
    {
        $value = unpack('v', $data, $at);

        return $value !== false && \is_int($value[1] ?? null) ? $value[1] : 0;
    }

    private static function u32(string $data, int $at): int
    {
        $value = unpack('V', $data, $at);

        return $value !== false && \is_int($value[1] ?? null) ? $value[1] : 0;
    }

    /** @param resource $file */
    private static function read($file, int $length, string $archive): string
    {
        $data = $length <= 0 ? '' : fread($file, $length);
        if ($data === false || \strlen($data) < $length) {
            throw new \RuntimeException("{$archive}: truncated");
        }

        return $data;
    }

    /**
     * @param resource $file
     * @param resource $out
     */
    private static function inflate($file, $out, int $compressed, string $archive): void
    {
        $inflater = inflate_init(\ZLIB_ENCODING_RAW);
        if ($inflater === false) {
            throw new \RuntimeException("{$archive}: cannot inflate");
        }
        $remaining = $compressed;
        while ($remaining > 0) {
            $chunk = fread($file, min($remaining, self::CHUNK));
            if ($chunk === false || $chunk === '') {
                throw new \RuntimeException("{$archive}: truncated");
            }
            $remaining -= \strlen($chunk);
            $data = @inflate_add($inflater, $chunk, $remaining > 0 ? \ZLIB_SYNC_FLUSH : \ZLIB_FINISH);
            if ($data === false) {
                throw new \RuntimeException("{$archive}: " . Paths::lastError('invalid deflate data'));
            }
            if (fwrite($out, $data) !== \strlen($data)) {
                throw new \RuntimeException("{$archive}: " . Paths::lastError('cannot write an extracted file'));
            }
        }
    }

    /**
     * @param resource $file
     * @param resource $out
     */
    private static function copy($file, $out, int $length, string $archive): void
    {
        if (stream_copy_to_stream($file, $out, $length) !== $length) {
            throw new \RuntimeException("{$archive}: truncated");
        }
    }
}
