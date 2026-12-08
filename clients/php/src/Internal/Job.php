<?php

declare(strict_types=1);

namespace GGen\Internal;

use GGen\Cancellation;
use GGen\GGenException;
use GGen\LogRecord;
use GGen\Progress;

/** A submitted job and what the session has reported of it. @internal */
final class Job
{
    public Progress $progress;
    public bool $done = false;
    /** @var array<mixed>|null */
    public ?array $value = null;
    public ?\Throwable $error = null;
    /** What a callback threw; the job is cancelled and then fails with it. */
    public ?\Throwable $failure = null;
    public bool $cancelSent = false;

    /**
     * @param (callable(Progress): void)|null  $onProgress
     * @param (callable(LogRecord): void)|null $onLog
     */
    public function __construct(
        public readonly string $id,
        private $onProgress,
        private $onLog,
        public readonly ?Cancellation $cancellation,
    ) {
        $this->progress = new Progress('queued');
    }

    /** @param array<mixed> $message */
    public function handle(array $message): void
    {
        switch ($message['type'] ?? null) {
            case 'status':
                $this->progress = new Progress(
                    Json::string($message, 'status'),
                    Json::int($message, 'queuePosition'),
                );
                if ($this->onProgress !== null) {
                    ($this->onProgress)($this->progress);
                }
                break;
            case 'progress':
                $progress = \is_array($message['progress'] ?? null) ? $message['progress'] : [];
                $stage = $progress['stage'] ?? null;
                $this->progress = new Progress(
                    $this->progress->status,
                    $this->progress->queuePosition,
                    \is_string($stage) ? $stage : null,
                    Json::int($progress, 'completed'),
                    Json::int($progress, 'total'),
                );
                if ($this->onProgress !== null) {
                    ($this->onProgress)($this->progress);
                }
                break;
            case 'log':
                if ($this->onLog !== null) {
                    $record = $message['record'] ?? null;
                    ($this->onLog)(LogRecord::from(\is_array($record) ? $record : []));
                }
                break;
        }
    }

    /** @param array<mixed> $message */
    public function succeed(array $message): void
    {
        $this->settle(null, $message);
    }

    public function reject(\Throwable $error): void
    {
        $this->settle($error, null);
    }

    public function cancelRequested(): bool
    {
        return $this->failure !== null || ($this->cancellation?->isCancelled() ?? false);
    }

    /** @param array<mixed>|null $value */
    private function settle(?\Throwable $error, ?array $value): void
    {
        if ($this->done) {
            return;
        }
        $this->done = true;
        $this->error = $this->failure ?? $error;
        $this->value = $this->failure === null ? $value : null;
    }

    public static function cancelled(string $id): GGenException
    {
        return new GGenException('CANCELLED', "job {$id} was cancelled");
    }
}
