<?php

declare(strict_types=1);

namespace GGen;

/**
 * Cancels the job it is passed to. `cancel` may be called from a progress or log callback
 * or from a signal handler.
 */
final class Cancellation
{
    private bool $cancelled = false;

    public function cancel(): void
    {
        $this->cancelled = true;
    }

    public function isCancelled(): bool
    {
        return $this->cancelled;
    }
}
