<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Child;
use GGen\Internal\Json;
use GGen\Internal\StderrFile;

/** One `ggen serve` process. It lives until `close`, or until the object is destroyed. */
final class GGenServer
{
    /** The URL to pass to `GGen::open`: the loopback address when it listens on every address. */
    public readonly string $url;
    private ?GGenException $exitError = null;
    private string $stderr = '';
    private bool $exited = false;
    private bool $closing = false;

    private function __construct(
        private readonly string $binary,
        private readonly Child $child,
        private readonly StderrFile $stderrFile,
        public readonly string $backend,
        /** The address it listens on. */
        public readonly string $host,
        public readonly int $port,
    ) {
        $this->url = 'http://' . self::urlHost($host) . ":{$port}";
    }

    public function __destruct()
    {
        try {
            $this->close();
        } catch (\Throwable) {
        }
    }

    /**
     * @internal
     *
     * @param list<string>          $args
     * @param array<string, string> $env
     */
    public static function start(string $binary, string $backend, array $args, array $env): self
    {
        $stderrFile = StderrFile::create($binary);
        try {
            $child = Child::start($binary, ['serve', ...$args, '--exit-on-stdin-eof'], ['pipe', 'w'], $stderrFile->descriptor(), $env);
        } catch (GGenException $e) {
            $stderrFile->remove();
            throw $e;
        }
        $line = fgets($child->pipes[1]);
        @fclose($child->pipes[1]);
        $event = $line === false ? null : Json::decode(rtrim($line, "\r\n"));
        if (
            $event !== null
            && ($event['event'] ?? null) === 'listening'
            && \is_string($event['host'] ?? null)
            && \is_int($event['port'] ?? null)
        ) {
            return new self($binary, $child, $stderrFile, $backend, $event['host'], $event['port']);
        }
        $server = new self($binary, $child, $stderrFile, $backend, '', 0);
        if ($line !== false) {
            $child->kill();
        }
        $server->closing = true;
        $child->closeStdin();
        $error = $server->awaitExit();
        throw $line === false
            ? $error ?? new GGenException('PROCESS_EXITED', "{$binary} exited with 0", stderr: $server->stderr)
            : new GGenException('PROCESS_EXITED', "{$binary}: unexpected output: " . rtrim($line, "\r\n"));
    }

    /** The process ID of `ggen serve`. */
    public function pid(): int
    {
        return $this->child->pid;
    }

    /**
     * Waits for the process to exit.
     *
     * @throws GGenException `PROCESS_EXITED` with its stderr unless it exited after `close` or with status 0
     */
    public function wait(): void
    {
        $error = $this->awaitExit();
        if ($error !== null && !$this->closing) {
            throw $error;
        }
    }

    /** Cancels unfinished jobs and ends the process. */
    public function close(): void
    {
        $this->closing = true;
        $this->child->closeStdin();
        $this->awaitExit();
    }

    public function isClosed(): bool
    {
        return $this->exited;
    }

    private function awaitExit(): ?GGenException
    {
        if ($this->exited) {
            return $this->exitError;
        }
        $status = $this->child->wait($this->stderrFile->trim(...));
        $this->exited = true;
        $this->stderr = $this->stderrFile->tail();
        $this->stderrFile->remove();

        return $this->exitError = $status === [0, null] ? null : Child::exited($this->binary, $status, $this->stderr);
    }

    private static function urlHost(string $host): string
    {
        if ($host === '0.0.0.0') {
            return '127.0.0.1';
        }
        if ($host === '::') {
            return '[::1]';
        }

        return filter_var($host, FILTER_VALIDATE_IP, FILTER_FLAG_IPV6) === false ? $host : "[{$host}]";
    }
}
