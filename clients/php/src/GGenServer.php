<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;
use GGen\Internal\Paths;

/** One `ggen serve` process. It lives until `close`, or until the object is destroyed. */
final class GGenServer
{
    private const STDERR_TAIL = 16 * 1024;

    /** The URL to pass to `GGen::open`: the loopback address when it listens on every address. */
    public readonly string $url;
    /** @var resource|null */
    private $stdin;
    private ?GGenException $exitError = null;
    private string $stderr = '';
    private bool $exited = false;
    private bool $closing = false;

    /**
     * @param resource $process
     * @param resource $stdin
     */
    private function __construct(
        private readonly string $binary,
        private $process,
        $stdin,
        private readonly int $pid,
        private readonly string $stderrFile,
        public readonly string $backend,
        /** The address it listens on. */
        public readonly string $host,
        public readonly int $port,
    ) {
        $this->stdin = $stdin;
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
        $stderrFile = tempnam(sys_get_temp_dir(), 'ggen-stderr-');
        if ($stderrFile === false) {
            throw new GGenException('PROCESS_EXITED', "{$binary}: " . Paths::lastError('cannot create a temporary file'));
        }
        $process = @proc_open(
            [$binary, 'serve', ...$args, '--exit-on-stdin-eof'],
            [0 => ['pipe', 'r'], 1 => ['pipe', 'w'], 2 => ['file', $stderrFile, 'w']],
            $pipes,
            null,
            [...array_filter(getenv(), static fn(string $name): bool => strtoupper($name) !== 'GGEN_API_KEY', ARRAY_FILTER_USE_KEY), ...$env],
            ['bypass_shell' => true, 'blocking_pipes' => true],
        );
        if (!\is_resource($process)) {
            @unlink($stderrFile);
            throw new GGenException('PROCESS_EXITED', "{$binary}: " . Paths::lastError('cannot start the process'));
        }
        $pid = proc_get_status($process)['pid'];
        $line = fgets($pipes[1]);
        @fclose($pipes[1]);
        $event = $line === false ? null : Json::decode(rtrim($line, "\r\n"));
        if (
            $event !== null
            && ($event['event'] ?? null) === 'listening'
            && \is_string($event['host'] ?? null)
            && \is_int($event['port'] ?? null)
        ) {
            return new self($binary, $process, $pipes[0], $pid, $stderrFile, $backend, $event['host'], $event['port']);
        }
        $server = new self($binary, $process, $pipes[0], $pid, $stderrFile, $backend, '', 0);
        if ($line !== false) {
            @proc_terminate($process, 9);
        }
        $server->closing = true;
        $server->closeStdin();
        $error = $server->awaitExit();
        throw $line === false
            ? $error ?? new GGenException('PROCESS_EXITED', "{$binary} exited with 0", stderr: $server->stderr)
            : new GGenException('PROCESS_EXITED', "{$binary}: unexpected output: " . rtrim($line, "\r\n"));
    }

    /** The process ID of `ggen serve`. */
    public function pid(): int
    {
        return $this->pid;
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
        $this->closeStdin();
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
        $status = proc_get_status($this->process);
        while ($status['running']) {
            usleep(10_000);
            $status = proc_get_status($this->process);
        }
        $this->exited = true;
        $this->closeStdin();
        @proc_close($this->process);
        $this->stderr = $this->readStderr();
        @unlink($this->stderrFile);
        if (!$status['signaled'] && $status['exitcode'] === 0) {
            return null;
        }
        $how = $status['signaled'] ? "signal {$status['termsig']}" : (string) $status['exitcode'];

        return $this->exitError = new GGenException('PROCESS_EXITED', "{$this->binary} exited with {$how}", stderr: $this->stderr);
    }

    private function readStderr(): string
    {
        $size = @filesize($this->stderrFile);
        if ($size === false) {
            return '';
        }
        $tail = @file_get_contents($this->stderrFile, false, null, max(0, $size - self::STDERR_TAIL));

        return $tail === false ? '' : $tail;
    }

    private function closeStdin(): void
    {
        if ($this->stdin !== null) {
            @fclose($this->stdin);
            $this->stdin = null;
        }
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
