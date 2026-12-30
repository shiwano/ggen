<?php

declare(strict_types=1);

namespace GGen\Internal;

use GGen\GGenException;

/**
 * A process of the binary, with a pipe for its stdin.
 *
 * @internal
 */
final class Child
{
    public const STDERR_TAIL = 16 * 1024;

    public readonly int $pid;
    /** @var resource|null */
    private $stdin;

    /**
     * @param resource             $process
     * @param array<int, resource> $pipes
     */
    private function __construct(private $process, public readonly array $pipes)
    {
        $this->pid = proc_get_status($process)['pid'];
        $this->stdin = $pipes[0];
    }

    /**
     * Without `env`, the process gets the environment of this one as it is; with it, that
     * environment without `GGEN_API_KEY` and with `env` over it.
     *
     * @param list<string>                       $args
     * @param list<string>|resource              $stdout
     * @param list<string>|resource              $stderr
     * @param array<string, string>|null         $env
     */
    public static function start(string $binary, array $args, $stdout, $stderr, ?array $env, ?string $name = null): self
    {
        $process = @proc_open(
            [$binary, ...$args],
            [0 => ['pipe', 'r'], 1 => $stdout, 2 => $stderr],
            $pipes,
            null,
            $env === null ? null : [...array_filter(getenv(), static fn(string $name): bool => strtoupper($name) !== 'GGEN_API_KEY', ARRAY_FILTER_USE_KEY), ...$env],
            ['bypass_shell' => true, 'blocking_pipes' => true],
        );
        if (!\is_resource($process)) {
            throw new GGenException('PROCESS_EXITED', ($name ?? $binary) . ': ' . Paths::lastError('cannot start the process'));
        }

        return new self($process, $pipes);
    }

    /** Writes `data`, or closes stdin when the process ended. */
    public function write(string $data): void
    {
        if ($this->stdin === null) {
            return;
        }
        $length = \strlen($data);
        for ($offset = 0; $offset < $length; $offset += $written) {
            $written = @fwrite($this->stdin, substr($data, $offset, 1 << 20));
            if ($written === false || $written === 0) {
                $this->closeStdin();

                return;
            }
        }
        fflush($this->stdin);
    }

    public function closeStdin(): void
    {
        if ($this->stdin !== null) {
            @fclose($this->stdin);
            $this->stdin = null;
        }
    }

    public function kill(): void
    {
        @proc_terminate($this->process, 9);
    }

    /**
     * Waits for the exit, calling `idle` while the process runs, closes the pipes, and returns the exit
     * status and the signal that ended the process.
     *
     * @param callable(): void $idle
     *
     * @return array{int, int|null}
     */
    public function wait(callable $idle): array
    {
        $status = proc_get_status($this->process);
        while ($status['running']) {
            $idle();
            usleep(10_000);
            $status = proc_get_status($this->process);
        }
        $this->closeStdin();
        @proc_close($this->process);

        return [$status['exitcode'], $status['signaled'] ? $status['termsig'] : null];
    }

    /** Waits for the exit without polling and returns the exit status. */
    public function close(): int
    {
        $this->closeStdin();

        return proc_close($this->process);
    }

    /** @param array{int, int|null} $status */
    public static function exited(string $binary, array $status, string $stderr, string $cause = ''): GGenException
    {
        [$code, $signal] = $status;

        return new GGenException('PROCESS_EXITED', "{$binary} exited with " . ($signal === null ? $code : "signal {$signal}") . $cause, stderr: $stderr);
    }
}
