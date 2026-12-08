<?php

declare(strict_types=1);

// The router of `php -S` serving the release of the binary cases, from GGEN_RELEASE_DIR.

$dir = (string) getenv('GGEN_RELEASE_DIR');
$version = (string) getenv('GGEN_RELEASE_VERSION');
$path = (string) parse_url((string) $_SERVER['REQUEST_URI'], PHP_URL_PATH);
file_put_contents("{$dir}/requests.log", "{$path}\n", FILE_APPEND | LOCK_EX);

$respond = static function (int $status, string $body): bool {
    http_response_code($status);
    header('Content-Type: application/octet-stream');
    header('Content-Length: ' . strlen($body));
    echo $body;

    return true;
};

if ($path === "/v{$version}/manifest.json") {
    $state = json_decode((string) file_get_contents("{$dir}/manifest.json"), true);

    return $respond(is_array($state) && is_int($state['status'] ?? null) ? $state['status'] : 500, is_array($state) && is_string($state['body'] ?? null) ? $state['body'] : '');
}
if (preg_match('#^/status/(\d+)$#', $path, $m) === 1) {
    return $respond((int) $m[1], '');
}
$file = "{$dir}/files{$path}";

return is_file($file) ? $respond(200, (string) file_get_contents($file)) : $respond(404, '');
