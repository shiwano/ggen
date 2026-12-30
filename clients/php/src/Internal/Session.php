<?php

declare(strict_types=1);

namespace GGen\Internal;

use GGen\GGenException;
use GGen\LogRecord;
use GGen\Provision;

/**
 * One `ggen session` process and the JSON lines exchanged with it. It is read only while
 * a caller waits for a job or an answer.
 *
 * @internal
 */
final class Session
{
    private const STDERR_TAIL = 16 * 1024;
    /** The default `--max-job-bytes` of `ggen session`. */
    public const MAX_LINE_BYTES = 16 << 20;
    private const POLL_MICROSECONDS = 200_000;

    /** @var resource */
    private $process;
    /** @var resource|null */
    private $stdin;
    /** @var resource|null */
    private $stdout;
    /** @var resource|null */
    private $stderrPipe;
    private ?string $stderrFile = null;
    /** Why `stream_select` stopped working; stdout is then read blocking. */
    private ?string $selectError = null;
    private string $stderr = '';
    private string $buffer = '';
    private bool $eof = false;
    private bool $ready = false;
    private ?GGenException $startError = null;
    /** What `onProvision` threw, or what interrupted the start; the session is ending, without calling `onProvision` again. */
    private ?\Throwable $provisionError = null;
    /** @var array<string, Job> */
    private array $jobs = [];
    /** @var array<string, array<mixed>|GGenException|false> */
    private array $answers = [];
    private ?GGenException $exitError = null;
    private bool $closing = false;
    private bool $closed = false;
    private bool $dispatching = false;
    public ?string $backend = null;
    public readonly int $pid;

    /**
     * `killOnInterrupt: false` ends an interrupted start by closing stdin, which lets the process stop
     * what it started, such as a Pod.
     *
     * @param list<string>                     $args
     * @param array<string, string>            $env
     * @param (callable(Provision): void)|null $onProvision
     */
    public static function start(string $binary, array $args, array $env, ?callable $onProvision = null, bool $killOnInterrupt = true): self
    {
        $session = new self($binary, $args, $env, $onProvision);
        try {
            $error = $session->awaitReady();
        } catch (\Throwable $e) {
            $session->provisionError = $e;
            if ($killOnInterrupt) {
                $session->kill();
            }
            $session->close();
            throw $e;
        }
        if ($error !== null) {
            $session->close();
            throw $error;
        }

        return $session;
    }

    /**
     * @param list<string>                     $args
     * @param array<string, string>            $env
     * @param (callable(Provision): void)|null $onProvision
     */
    private function __construct(private readonly string $binary, array $args, array $env, private readonly mixed $onProvision)
    {
        if (Paths::windows()) {
            // stream_select does not take the pipes of a process on Windows.
            $file = tempnam(sys_get_temp_dir(), 'ggen-stderr-');
            if ($file === false) {
                throw new GGenException('PROCESS_EXITED', "{$binary}: " . Paths::lastError('cannot create a temporary file'));
            }
            $this->stderrFile = $file;
            $stderr = ['file', $file, 'w'];
        } else {
            $stderr = ['pipe', 'w'];
        }
        $process = @proc_open(
            [$binary, 'session', ...$args],
            [0 => ['pipe', 'r'], 1 => ['pipe', 'w'], 2 => $stderr],
            $pipes,
            null,
            Binary::environment($env),
            ['bypass_shell' => true, 'blocking_pipes' => true],
        );
        if (!\is_resource($process)) {
            $this->removeStderrFile();
            throw new GGenException('PROCESS_EXITED', "{$binary}: " . Paths::lastError('cannot start the process'));
        }
        $this->process = $process;
        $this->pid = proc_get_status($process)['pid'];
        $this->stdin = $pipes[0];
        $this->stdout = $pipes[1];
        if ($this->stderrFile === null) {
            $this->stderrPipe = $pipes[2];
            stream_set_blocking($pipes[1], false);
            stream_set_blocking($pipes[2], false);
        }
    }

    public function __destruct()
    {
        if ($this->closed || $this->dispatching) {
            return;
        }
        try {
            $this->close();
        } catch (\Throwable) {
        }
    }

    /** The end of the process's stderr. */
    public function stderr(): string
    {
        if ($this->stderrFile === null) {
            return $this->stderr;
        }
        $size = @filesize($this->stderrFile);
        if ($size === false) {
            return $this->stderr;
        }
        $tail = @file_get_contents($this->stderrFile, false, null, max(0, $size - self::STDERR_TAIL));

        return $tail === false ? $this->stderr : $tail;
    }

    /** @param array<mixed> $request */
    public function submit(Job $job, array $request): void
    {
        $this->checkWaiting();
        $line = Json::encode(['type' => 'submit', 'id' => $job->id, 'request' => $request]);
        if (\strlen($line) + 1 > self::MAX_LINE_BYTES) {
            throw new GGenException('PAYLOAD_TOO_LARGE', 'the request exceeds ' . self::MAX_LINE_BYTES . ' bytes');
        }
        $abandoned = $this->jobs[$job->id] ?? null;
        while ($abandoned !== null && $abandoned->abandoned && !$abandoned->done && !$this->eof) {
            if ($job->cancellation?->isCancelled() ?? false) {
                throw Job::cancelled($job->id);
            }
            $this->pump();
        }
        $this->checkOpen();
        if (isset($this->jobs[$job->id])) {
            throw new GGenException('JOB_CONFLICT', "job {$job->id} is already running");
        }
        $this->jobs[$job->id] = $job;
        $this->send($line);
    }

    /**
     * Reads the session until `job` ends; returns its `succeeded` message or throws its error.
     *
     * @return array<mixed>
     */
    public function wait(Job $job): array
    {
        $this->checkWaiting();
        try {
            while (!$job->done) {
                if (!$job->cancelSent && $job->cancelRequested()) {
                    $this->cancel($job);
                }
                $this->pump();
            }
        } catch (\Throwable $e) {
            if (!$job->done) {
                $job->abandoned = true;
                if (!$job->cancelSent) {
                    try {
                        $this->cancel($job);
                    } catch (\Throwable) {
                    }
                }
            }
            throw $e;
        }
        if ($job->error !== null) {
            throw $job->error;
        }

        return $job->value ?? [];
    }

    /**
     * Asks the process for the server state now.
     *
     * @return array<mixed>
     */
    public function health(): array
    {
        $this->checkWaiting();
        $this->checkOpen();
        $id = Paths::uuid();
        $this->answers[$id] = false;
        $this->send(Json::encode(['type' => 'health', 'id' => $id]));
        while ($this->answers[$id] === false) {
            $this->pump();
        }
        $answer = $this->answers[$id];
        unset($this->answers[$id]);
        if ($answer instanceof GGenException) {
            throw $answer;
        }

        return $answer;
    }

    /** Closes stdin, which cancels the jobs left, and waits for the process to exit. */
    public function close(): void
    {
        if ($this->closed) {
            return;
        }
        $this->checkWaiting();
        $this->closing = true;
        $this->closeStdin();
        while (!$this->eof) {
            $this->pump();
        }
        $this->closed = true;
    }

    public function isClosed(): bool
    {
        return $this->closed;
    }

    public function kill(): void
    {
        if ($this->stdout !== null) {
            @proc_terminate($this->process, 9);
        }
    }

    /** Refuses to wait in a progress or log callback, which runs while the session is read. */
    private function checkWaiting(): void
    {
        if ($this->dispatching) {
            throw new \LogicException('a progress or log callback cannot wait for a job or the session');
        }
    }

    private function checkOpen(): void
    {
        if ($this->exitError !== null) {
            throw $this->exitError;
        }
        if ($this->closing) {
            throw new GGenException('PROCESS_EXITED', 'the session is closed');
        }
    }

    private function awaitReady(): ?\Throwable
    {
        while (!$this->ready && $this->startError === null && $this->provisionError === null && !$this->eof) {
            $this->pump();
        }
        if ($this->provisionError !== null) {
            return $this->provisionError;
        }
        if ($this->ready) {
            return null;
        }

        return $this->startError ?? $this->exitError;
    }

    private function cancel(Job $job): void
    {
        $job->cancelSent = true;
        $this->send(Json::encode(['type' => 'cancel', 'id' => $job->id]));
    }

    private function send(string $line): void
    {
        if ($this->stdin === null) {
            return;
        }
        $data = $line . "\n";
        $length = \strlen($data);
        for ($offset = 0; $offset < $length; $offset += $written) {
            $written = @fwrite($this->stdin, substr($data, $offset, 1 << 20));
            if ($written === false || $written === 0) {
                // The process ended; reading its stdout to the end reports how.
                $this->closeStdin();

                return;
            }
        }
        fflush($this->stdin);
    }

    private function closeStdin(): void
    {
        if ($this->stdin !== null) {
            @fclose($this->stdin);
            $this->stdin = null;
        }
    }

    /** Reads what the process wrote and handles each complete line, or its exit at the end of stdout. */
    private function pump(): void
    {
        if ($this->eof || $this->stdout === null) {
            $this->eof = true;

            return;
        }
        if ($this->stderrFile !== null || $this->selectError !== null) {
            $this->readStdout();
        } else {
            $read = $this->stderrPipe === null ? [$this->stdout] : [$this->stdout, $this->stderrPipe];
            $write = null;
            $except = null;
            error_clear_last();
            $ready = @stream_select($read, $write, $except, 0, self::POLL_MICROSECONDS);
            if ($ready === false) {
                $this->selectFailed();

                return;
            }
            if ($ready === 0) {
                return;
            }
            foreach ($read as $stream) {
                if ($stream === $this->stdout) {
                    $this->readStdout();
                } else {
                    $this->readStderr();
                }
            }
        }
        while (($at = strpos($this->buffer, "\n")) !== false) {
            $line = substr($this->buffer, 0, $at);
            $this->buffer = substr($this->buffer, $at + 1);
            $this->line($line);
        }
        if ($this->eof) {
            if ($this->buffer !== '') {
                $line = $this->buffer;
                $this->buffer = '';
                $this->line($line);
            }
            $this->exited();
        }
    }

    /**
     * A signal interrupts the wait, and the caller checks its cancellation again. Any other failure,
     * such as a descriptor above FD_SETSIZE, ends the process, whose stdout is then read to its end.
     */
    private function selectFailed(): void
    {
        $message = error_get_last()['message'] ?? 'stream_select failed';
        if (str_contains($message, 'Interrupted system call')) {
            return;
        }
        $this->selectError = strtok($message, "\n") ?: $message;
        $this->kill();
        if ($this->stderrPipe !== null) {
            @fclose($this->stderrPipe);
            $this->stderrPipe = null;
        }
        if ($this->stdout !== null) {
            stream_set_blocking($this->stdout, true);
        }
    }

    private function readStdout(): void
    {
        if ($this->stdout === null) {
            return;
        }
        $chunk = @fread($this->stdout, 65536);
        if ($chunk === false || $chunk === '') {
            if (feof($this->stdout) || $chunk === false) {
                $this->eof = true;
            }

            return;
        }
        $this->buffer .= $chunk;
    }

    private function readStderr(): void
    {
        if ($this->stderrPipe === null) {
            return;
        }
        $chunk = @fread($this->stderrPipe, 65536);
        if ($chunk === false || ($chunk === '' && feof($this->stderrPipe))) {
            @fclose($this->stderrPipe);
            $this->stderrPipe = null;

            return;
        }
        $this->stderr = substr($this->stderr . $chunk, -self::STDERR_TAIL);
    }

    private function line(string $line): void
    {
        $message = Json::decode($line);
        if ($message === null) {
            return;
        }
        if ($this->ready) {
            $this->receive($message);

            return;
        }
        $type = $message['type'] ?? null;
        if ($type === 'provision') {
            $this->provision($message);
        } elseif ($type === 'ready') {
            $this->ready = true;
            $health = \is_array($message['health'] ?? null) ? $message['health'] : [];
            $backend = $health['backend'] ?? null;
            $this->backend = \is_string($backend) ? $backend : null;
        } elseif ($type === 'error' && $this->startError === null) {
            $error = $message['error'] ?? null;
            $this->startError = GGenException::fromDetail($error, stderr: $this->stderr());
        }
    }

    /**
     * A callback that throws ends the session, and `start` throws its exception.
     *
     * @param array<mixed> $message
     */
    private function provision(array $message): void
    {
        if ($this->onProvision === null || $this->provisionError !== null) {
            return;
        }
        try {
            ($this->onProvision)(Provision::from($message));
        } catch (\Throwable $e) {
            $this->provisionError = $e;
            $this->closeStdin();
        }
    }

    /** @param array<mixed> $message */
    private function receive(array $message): void
    {
        $id = $message['id'] ?? null;
        $type = $message['type'] ?? null;
        if (!\is_string($id)) {
            if ($type === 'error') {
                $this->rejectUnmatched($message);
            }

            return;
        }
        $error = $message['error'] ?? null;
        if (($type === 'health' || $type === 'error') && \array_key_exists($id, $this->answers)) {
            $health = $message['health'] ?? null;
            $this->answers[$id] = $type === 'health'
                ? (\is_array($health) ? $health : [])
                : GGenException::fromDetail($error);

            return;
        }
        $job = $this->jobs[$id] ?? null;
        if ($job === null) {
            return;
        }
        $unreadable = match ($type) {
            'status' => \is_string($message['status'] ?? null) ? null : 'status without status',
            'succeeded' => \is_array($message['outputs'] ?? []) ? null : 'succeeded without outputs',
            default => null,
        };
        if ($unreadable !== null) {
            $failure = new GGenException('INTERNAL', "an unreadable event: {$unreadable}");
            if ($type === 'succeeded') {
                unset($this->jobs[$id]);
                $job->reject($failure);
            } else {
                $job->failure ??= $failure;
            }

            return;
        }
        switch ($type) {
            case 'status':
            case 'log':
                if ($job->failure === null && !$job->abandoned) {
                    $this->notify($job, $message);
                }
                break;
            case 'succeeded':
                unset($this->jobs[$id]);
                $job->succeed($message);
                break;
            case 'failed':
                unset($this->jobs[$id]);
                $log = [];
                foreach (\is_array($message['log'] ?? null) ? $message['log'] : [] as $record) {
                    $log[] = LogRecord::from(\is_array($record) ? $record : []);
                }
                $job->reject(GGenException::fromDetail($error, $log));
                break;
            case 'cancelled':
                unset($this->jobs[$id]);
                $job->reject(Job::cancelled($id));
                break;
            case 'error':
                unset($this->jobs[$id]);
                $job->reject(GGenException::fromDetail($error));
                break;
        }
    }

    /**
     * An error the process could not give an ID, as for a line it cannot parse, belongs to the one
     * command a caller waits for.
     *
     * @param array<mixed> $message
     */
    private function rejectUnmatched(array $message): void
    {
        $error = GGenException::fromDetail($message['error'] ?? null);
        $jobs = $this->jobs;
        $this->jobs = [];
        foreach ($jobs as $job) {
            $job->reject($error);
        }
        foreach ($this->answers as $id => $answer) {
            if ($answer === false) {
                $this->answers[$id] = $error;
            }
        }
    }

    /**
     * A callback that throws cancels its own job, which then fails with that exception.
     *
     * @param array<mixed> $message
     */
    private function notify(Job $job, array $message): void
    {
        $this->dispatching = true;
        try {
            $job->handle($message);
        } catch (\Throwable $e) {
            $job->failure = $e;
        } finally {
            $this->dispatching = false;
        }
    }

    private function exited(): void
    {
        if ($this->stdout === null) {
            return;
        }
        $deadline = microtime(true) + 1;
        while ($this->stderrPipe !== null && microtime(true) < $deadline) {
            $read = [$this->stderrPipe];
            $write = null;
            $except = null;
            if (@stream_select($read, $write, $except, 0, 100_000) > 0) {
                $this->readStderr();
            }
        }
        $status = proc_get_status($this->process);
        while ($status['running']) {
            usleep(10_000);
            $status = proc_get_status($this->process);
        }
        $this->closeStdin();
        @fclose($this->stdout);
        $this->stdout = null;
        if ($this->stderrPipe !== null) {
            @fclose($this->stderrPipe);
            $this->stderrPipe = null;
        }
        @proc_close($this->process);
        $stderr = $this->stderr();
        $this->stderr = $stderr;
        $this->removeStderrFile();
        $how = $status['signaled'] ? " with signal {$status['termsig']}" : " with {$status['exitcode']}";
        $cause = $this->selectError === null ? '' : " after {$this->selectError}";
        $error = new GGenException('PROCESS_EXITED', "{$this->binary} exited{$how}{$cause}", stderr: $stderr);
        $this->exitError = $error;
        $jobs = $this->jobs;
        $this->jobs = [];
        foreach ($jobs as $job) {
            $job->reject($this->closing ? new GGenException('CANCELLED', 'the session was closed') : $error);
        }
        foreach ($this->answers as $id => $answer) {
            if ($answer === false) {
                $this->answers[$id] = $error;
            }
        }
    }

    private function removeStderrFile(): void
    {
        if ($this->stderrFile !== null) {
            @unlink($this->stderrFile);
            $this->stderrFile = null;
        }
    }
}
