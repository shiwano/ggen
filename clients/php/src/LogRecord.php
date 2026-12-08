<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** One line of a job log. */
final readonly class LogRecord
{
    public function __construct(
        public string $level,
        public string $message,
    ) {}

    /**
     * @internal
     *
     * @param array<mixed> $record
     */
    public static function from(array $record): self
    {
        return new self(Json::string($record, 'level'), Json::string($record, 'message'));
    }
}
