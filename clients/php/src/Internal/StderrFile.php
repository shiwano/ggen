<?php

declare(strict_types=1);

namespace GGen\Internal;

use GGen\GGenException;

/**
 * The file a process appends its stderr to where a pipe cannot be read. `trim` bounds its size.
 *
 * @internal
 */
final class StderrFile
{
    private const TAIL = 16 * 1024;
    private const LIMIT = 1 << 20;

    private string $trimmed = '';

    /** @param resource $stream */
    private function __construct(private readonly string $path, private $stream) {}

    public static function create(string $binary): self
    {
        $path = tempnam(sys_get_temp_dir(), 'ggen-stderr-');
        if ($path === false) {
            throw new GGenException('PROCESS_EXITED', "{$binary}: " . Paths::lastError('cannot create a temporary file'));
        }

        $stream = @fopen($path, 'ae');
        if ($stream === false) {
            $error = Paths::lastError('cannot open the temporary file');
            @unlink($path);
            throw new GGenException('PROCESS_EXITED', "{$binary}: {$error}");
        }

        return new self($path, $stream);
    }

    /** @return resource the descriptor for `proc_open` */
    public function descriptor()
    {
        return $this->stream;
    }

    /** Empties the file once it is over the limit, keeping its tail. */
    public function trim(): void
    {
        if ($this->size() <= self::LIMIT) {
            return;
        }
        $reader = @fopen($this->path, 'r');
        if ($reader === false) {
            return;
        }
        fseek($reader, -self::TAIL, SEEK_END);
        $text = '';
        // Until nothing is left, as what the process writes before the truncation is lost.
        while (($chunk = (string) fread($reader, 1 << 16)) !== '') {
            $text = substr($text . $chunk, -self::TAIL);
        }
        $this->trimmed = $text;
        // Windows does not append: the process goes on at the position it shares with this stream.
        fseek($this->stream, 0);
        ftruncate($this->stream, 0);
        fclose($reader);
    }

    /** The end of the process's stderr. */
    public function tail(): string
    {
        $text = @file_get_contents($this->path, false, null, max(0, $this->size() - self::TAIL));

        return substr($this->trimmed . ltrim((string) $text, "\0"), -self::TAIL);
    }

    public function remove(): void
    {
        @fclose($this->stream);
        @unlink($this->path);
    }

    private function size(): int
    {
        clearstatcache(true, $this->path);

        return (int) @filesize($this->path);
    }
}
