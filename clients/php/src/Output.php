<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;
use GGen\Internal\Moves;
use GGen\Internal\Paths;

/** An output file. It is removed after `outputTtl` or at `close` unless saved. */
abstract class Output
{
    public readonly string $name;
    public readonly string $mediaType;
    public readonly int $size;
    public readonly string $sha256;
    private readonly string $origin;

    /**
     * @internal
     *
     * @param array<mixed> $output
     */
    public function __construct(array $output, private readonly Moves $moves)
    {
        $this->name = Json::string($output, 'name');
        $this->mediaType = Json::string($output, 'mediaType');
        $this->size = Json::int($output, 'size') ?? 0;
        $this->sha256 = Json::string($output, 'sha256');
        $this->origin = Json::string($output, 'file');
    }

    /** The absolute path of the file. */
    public function file(): string
    {
        $moved = $this->moves->get($this->origin);
        if ($moved === null) {
            return $this->origin;
        }
        clearstatcache(true, $moved['path']);
        $now = @stat($moved['path']);
        if ($now !== false && ($now['dev'] !== $moved['dev'] || $now['ino'] !== $moved['ino'])) {
            throw new \RuntimeException("{$moved['path']} no longer holds {$this->name}; it was overwritten");
        }

        return $moved['path'];
    }

    /** The bytes of the file. */
    public function bytes(): string
    {
        $file = $this->file();
        $bytes = @file_get_contents($file);
        if ($bytes === false) {
            throw new \RuntimeException("{$file}: " . Paths::lastError('cannot read the file'));
        }

        return $bytes;
    }

    /**
     * Opens the file for reading; the caller closes it.
     *
     * @return resource
     */
    public function open()
    {
        $file = $this->file();
        $stream = @fopen($file, 'rb');
        if ($stream === false) {
            throw new \RuntimeException("{$file}: " . Paths::lastError('cannot open the file'));
        }

        return $stream;
    }

    /**
     * The parsed contents of a file of JSON.
     *
     * @return array<mixed>
     */
    protected function json(): array
    {
        return Json::decode($this->bytes()) ?? throw new \RuntimeException("{$this->file()}: not JSON");
    }

    /** Moves the file to `path` and returns its absolute path; `file()` is that path afterwards, also in a resubmitted job's result. */
    public function save(string $path): string
    {
        $target = Paths::absolute($path);
        Paths::mkdir(\dirname($target));
        $source = $this->file();
        if (!@rename($source, $target)) {
            throw new \RuntimeException("{$source} -> {$target}: " . Paths::lastError('cannot move the file'));
        }
        clearstatcache(true, $target);
        $identity = stat($target);
        if ($identity === false) {
            throw new \RuntimeException("{$target}: " . Paths::lastError('cannot stat the file'));
        }
        $this->moves->set($this->origin, $target, $identity['dev'], $identity['ino']);

        return $target;
    }
}
