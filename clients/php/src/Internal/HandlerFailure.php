<?php

declare(strict_types=1);

namespace GGen\Internal;

/**
 * @internal
 *
 * What `onDownload` threw, which ends the resolution as it is.
 */
final class HandlerFailure extends \Exception
{
    public function __construct(public readonly \Throwable $thrown)
    {
        parent::__construct($thrown->getMessage(), 0, $thrown);
    }

    /**
     * Throws what `onDownload` threw in place of its `HandlerFailure`.
     *
     * @template T
     *
     * @param callable(): T $body
     *
     * @return T
     */
    public static function unwrap(callable $body): mixed
    {
        try {
            return $body();
        } catch (HandlerFailure $e) {
            throw $e->thrown;
        }
    }
}
