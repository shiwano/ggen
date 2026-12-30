<?php

declare(strict_types=1);

// Serves the first half of `<archives>/<name>.zip` at `/stalled/<name>.zip`, then nothing until the client disconnects.

$server = stream_socket_server('tcp://127.0.0.1:0');
if ($server === false) {
    exit(1);
}
echo stream_socket_get_name($server, false) . "\n";
while (($client = stream_socket_accept($server, -1)) !== false) {
    $path = explode(' ', (string) fgets($client))[1] ?? '';
    while (trim((string) fgets($client)) !== '') {
    }
    $body = (string) file_get_contents($argv[1] . '/' . basename($path));
    fwrite($client, "HTTP/1.1 200 OK\r\nContent-Length: " . strlen($body) . "\r\n\r\n" . substr($body, 0, intdiv(strlen($body), 2)));
    stream_set_timeout($client, PHP_INT_MAX);
    fread($client, 1);
    fclose($client);
}
