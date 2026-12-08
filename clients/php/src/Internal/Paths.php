<?php

declare(strict_types=1);

namespace GGen\Internal;

/** @internal */
final class Paths
{
    public static function windows(): bool
    {
        return \PHP_OS_FAMILY === 'Windows';
    }

    public static function join(string ...$parts): string
    {
        return implode(\DIRECTORY_SEPARATOR, $parts);
    }

    /** The absolute form of `path`, without `.` and `..` segments. */
    public static function absolute(string $path): string
    {
        $windows = self::windows();
        if ($windows) {
            $path = str_replace('/', '\\', $path);
        }
        $separator = \DIRECTORY_SEPARATOR;
        $prefix = '';
        if ($windows && preg_match('/^([A-Za-z]:)\\\\/', $path, $m) === 1) {
            $prefix = $m[1];
            $path = substr($path, 2);
        } elseif ($windows && str_starts_with($path, '\\\\')) {
            $prefix = '\\';
            $path = substr($path, 1);
        } elseif (!str_starts_with($path, $separator)) {
            $cwd = getcwd();
            if ($cwd === false) {
                throw new \RuntimeException("{$path}: the current directory is unknown");
            }

            return self::absolute($cwd . $separator . $path);
        }
        $segments = [];
        foreach (explode($separator, $path) as $segment) {
            if ($segment === '' || $segment === '.') {
                continue;
            }
            if ($segment === '..') {
                array_pop($segments);
                continue;
            }
            $segments[] = $segment;
        }

        return $prefix . $separator . implode($separator, $segments);
    }

    public static function mkdir(string $dir): void
    {
        if (is_dir($dir)) {
            return;
        }
        if (!@mkdir($dir, 0o777, true) && !is_dir($dir)) {
            throw new \RuntimeException("{$dir}: " . self::lastError('cannot create the directory'));
        }
    }

    public static function removeTree(string $path): void
    {
        if (is_link($path) || is_file($path)) {
            @unlink($path);

            return;
        }
        if (!is_dir($path)) {
            return;
        }
        foreach (scandir($path) ?: [] as $name) {
            if ($name !== '.' && $name !== '..') {
                self::removeTree($path . \DIRECTORY_SEPARATOR . $name);
            }
        }
        @rmdir($path);
    }

    public static function lastError(string $fallback): string
    {
        $error = error_get_last();
        error_clear_last();
        if ($error === null) {
            return $fallback;
        }

        return preg_replace('/^\w+\([^)]*\): /', '', $error['message']) ?? $error['message'];
    }

    public static function uuid(): string
    {
        $bytes = random_bytes(16);
        $bytes[6] = \chr((\ord($bytes[6]) & 0x0F) | 0x40);
        $bytes[8] = \chr((\ord($bytes[8]) & 0x3F) | 0x80);
        $hex = bin2hex($bytes);

        return \sprintf(
            '%s-%s-%s-%s-%s',
            substr($hex, 0, 8),
            substr($hex, 8, 4),
            substr($hex, 12, 4),
            substr($hex, 16, 4),
            substr($hex, 20),
        );
    }
}
