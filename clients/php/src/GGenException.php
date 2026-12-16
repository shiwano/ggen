<?php

declare(strict_types=1);

namespace GGen;

/**
 * Every failure of this package. `errorCode` is the server's `ErrorCode`, `BINARY_UNAVAILABLE`,
 * `PROCESS_EXITED` or `CANCELLED`.
 */
final class GGenException extends \RuntimeException
{
    /**
     * @param list<LogRecord>|null $log
     */
    public function __construct(
        public readonly string $errorCode,
        string $message,
        public readonly ?string $field = null,
        public readonly ?array $log = null,
        public readonly ?string $stderr = null,
        ?\Throwable $previous = null,
    ) {
        parent::__construct($message, 0, $previous);
    }

    /**
     * @internal
     *
     * @param list<LogRecord>|null $log
     */
    public static function fromDetail(mixed $detail, ?array $log = null, ?string $stderr = null): self
    {
        if (!\is_array($detail)) {
            return new self('INTERNAL', 'an error event without an error', null, $log, $stderr);
        }
        $field = $detail['field'] ?? null;

        return new self(
            \is_string($detail['code'] ?? null) ? $detail['code'] : 'INTERNAL',
            \is_string($detail['message'] ?? null) ? $detail['message'] : '',
            \is_string($field) ? $field : null,
            $log,
            $stderr,
        );
    }
}
