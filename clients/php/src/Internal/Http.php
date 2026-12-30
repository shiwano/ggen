<?php

declare(strict_types=1);

namespace GGen\Internal;

/** @internal */
final class Http
{
    private const REDIRECTS = 5;
    private const CHUNK = 1 << 16;
    private const IDLE_TIMEOUT_MS = 60_000;

    /** The body of a successful GET. */
    public static function get(string $url): string
    {
        $body = '';
        self::stream($url, static function (string $chunk) use (&$body): void {
            $body .= $chunk;
        });

        return $body;
    }

    /**
     * Passes each chunk of the body of a successful GET to `onChunk`, following redirects.
     *
     * @param callable(string): void $onChunk
     * @param int|null               $idleTimeout the milliseconds it may receive nothing
     */
    public static function stream(string $url, callable $onChunk, ?int $idleTimeout = null): void
    {
        $context = stream_context_create([
            'http' => [
                'method' => 'GET',
                'follow_location' => 1,
                'max_redirects' => self::REDIRECTS + 1,
                'ignore_errors' => true,
                'timeout' => ($idleTimeout ?? self::IDLE_TIMEOUT_MS) / 1000,
                'user_agent' => 'ggen-php',
                'protocol_version' => 1.1,
                'header' => "Connection: close\r\n",
            ],
        ]);
        error_clear_last();
        $stream = @fopen($url, 'rb', false, $context);
        if ($stream === false) {
            throw new \RuntimeException(Paths::lastError('the request failed'));
        }
        try {
            $headers = stream_get_meta_data($stream)['wrapper_data'] ?? [];
            $status = 0;
            $redirects = -1;
            foreach (\is_array($headers) ? $headers : [] as $header) {
                if (\is_string($header) && preg_match('#^HTTP/\S+\s+(\d{3})#', $header, $m) === 1) {
                    $status = (int) $m[1];
                    ++$redirects;
                }
            }
            if ($status >= 300 && $status < 400) {
                throw new \RuntimeException($redirects > self::REDIRECTS ? 'too many redirects' : "HTTP {$status}");
            }
            if ($status < 200 || $status >= 300) {
                throw new \RuntimeException("HTTP {$status}");
            }
            while (!feof($stream)) {
                $chunk = fread($stream, self::CHUNK);
                if (stream_get_meta_data($stream)['timed_out']) {
                    throw new \RuntimeException('the response timed out');
                }
                if ($chunk === false) {
                    throw new \RuntimeException(Paths::lastError('the response was cut off'));
                }
                if ($chunk !== '') {
                    $onChunk($chunk);
                }
            }
        } finally {
            fclose($stream);
        }
    }
}
