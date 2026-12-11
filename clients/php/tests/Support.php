<?php

declare(strict_types=1);

namespace GGen\Tests;

use GGen\Internal\Binary;
use GGen\Internal\Paths;
use GGen\Version;

final class Support
{
    public static function root(): string
    {
        return \dirname(__DIR__, 3);
    }

    public static function binary(): string
    {
        $binary = getenv('GGEN_BIN');

        return $binary === false || $binary === '' ? self::root() . '/target/debug/ggen' : $binary;
    }

    public static function media(string $name): string
    {
        return self::root() . "/tests/conformance/media/{$name}";
    }

    public static function temp(string $prefix): string
    {
        $dir = sys_get_temp_dir() . "/ggen-{$prefix}-" . Paths::uuid();
        mkdir($dir, 0o777, true);

        return $dir;
    }

    public static function remove(string ...$paths): void
    {
        foreach ($paths as $path) {
            Paths::removeTree($path);
        }
    }

    /** A `binaryDir` whose cpu backend, and metal on Apple Silicon, link to the binary under test. */
    public static function binaryDir(): string
    {
        $dir = self::temp('bin');
        $platform = Binary::platform();
        foreach ($platform === 'darwin-arm64' ? ['cpu', 'metal'] : ['cpu'] as $backend) {
            $bin = "{$dir}/" . Version::SERVER . "/{$platform}-{$backend}/bin";
            mkdir($bin, 0o777, true);
            symlink(self::binary(), $bin . (Paths::windows() ? '/ggen.exe' : '/ggen'));
        }

        return $dir;
    }

    /**
     * Starts `ggen serve` with `args`, runs `body` with its port, then ends it.
     *
     * @param list<string>          $args
     * @param array<string, string> $env
     * @param callable(int): void   $body
     */
    public static function serve(array $args, array $env, callable $body): void
    {
        $process = proc_open(
            [self::binary(), 'serve', '--exit-on-stdin-eof', ...$args],
            [0 => ['pipe', 'r'], 1 => ['pipe', 'w'], 2 => STDERR],
            $pipes,
            null,
            [...getenv(), ...$env],
        );
        if (!\is_resource($process)) {
            throw new \RuntimeException('cannot start ggen serve');
        }
        try {
            $line = fgets($pipes[1]);
            $ready = json_decode((string) $line, true);
            if (!\is_array($ready) || !\is_int($ready['port'] ?? null)) {
                throw new \RuntimeException("ggen serve printed {$line}");
            }
            $body($ready['port']);
        } finally {
            fclose($pipes[0]);
            fclose($pipes[1]);
            proc_close($process);
        }
    }

    /** A TCP port nothing listens on. */
    public static function freePort(): int
    {
        $server = stream_socket_server('tcp://127.0.0.1:0');
        if ($server === false) {
            throw new \RuntimeException('cannot bind a port');
        }
        $name = (string) stream_socket_get_name($server, false);
        fclose($server);

        return (int) substr($name, strrpos($name, ':') + 1);
    }

    public static function alive(int $pid): bool
    {
        return \function_exists('posix_kill') ? posix_kill($pid, 0) : file_exists("/proc/{$pid}");
    }
}
