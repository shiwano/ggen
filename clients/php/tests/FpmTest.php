<?php

declare(strict_types=1);

namespace GGen\Tests;

use PHPUnit\Framework\TestCase;

/** Runs `fpm/generate.php` under php-fpm, whose workers start without the environment of the test. */
final class FpmTest extends TestCase
{
    private string $dir;
    /** @var resource|null */
    private $fpm = null;
    private int $port = 0;

    protected function setUp(): void
    {
        $binary = self::fpmBinary();
        if ($binary === null) {
            if (getenv('GGEN_REQUIRE_FPM') === '1') {
                self::fail('php-fpm is not found; set PHP_FPM');
            }
            self::markTestSkipped('php-fpm is not found; set PHP_FPM');
        }
        $this->dir = Support::temp('fpm');
        $this->port = Support::freePort();
        file_put_contents("{$this->dir}/php-fpm.conf", <<<CONF
            [global]
            error_log = {$this->dir}/fpm.log
            daemonize = no

            [www]
            listen = 127.0.0.1:{$this->port}
            pm = static
            pm.max_children = 1
            clear_env = yes
            catch_workers_output = yes
            php_admin_flag[log_errors] = on
            php_admin_value[error_log] = {$this->dir}/php.log
            CONF);
        $fpm = proc_open(
            [$binary, '--nodaemonize', '--fpm-config', "{$this->dir}/php-fpm.conf"],
            [0 => ['pipe', 'r'], 1 => ['file', "{$this->dir}/stdout.log", 'w'], 2 => ['file', "{$this->dir}/stderr.log", 'w']],
            $pipes,
        );
        self::assertIsResource($fpm);
        $this->fpm = $fpm;
        for ($i = 0; $i < 100; ++$i) {
            $socket = @fsockopen('127.0.0.1', $this->port, $errno, $errstr, 0.1);
            if ($socket !== false) {
                fclose($socket);

                return;
            }
            usleep(50_000);
        }
        self::fail('php-fpm did not start: ' . file_get_contents("{$this->dir}/stderr.log"));
    }

    protected function tearDown(): void
    {
        if ($this->fpm !== null) {
            proc_terminate($this->fpm);
            proc_close($this->fpm);
            $this->fpm = null;
        }
        if (isset($this->dir)) {
            Support::remove($this->dir);
        }
    }

    private static function fpmBinary(): ?string
    {
        $configured = getenv('PHP_FPM');
        if ($configured !== false && $configured !== '') {
            return $configured;
        }
        $dir = \dirname(PHP_BINARY);
        $version = PHP_MAJOR_VERSION . '.' . PHP_MINOR_VERSION;
        foreach (["{$dir}/php-fpm", "{$dir}/../sbin/php-fpm", "/usr/sbin/php-fpm{$version}", '/usr/sbin/php-fpm'] as $candidate) {
            if (is_file($candidate) && is_executable($candidate)) {
                return $candidate;
            }
        }

        return null;
    }

    public function testASessionLivesForOneRequest(): void
    {
        $bin = Support::binaryDir();
        $models = Support::temp('models');
        try {
            $options = ['binaryDir' => $bin, 'modelDir' => $models, 'backend' => 'cpu', 'engine' => 'fake'];
            foreach (['first', 'second'] as $name) {
                $response = $this->request($options, "{$this->dir}/{$name}.png");
                self::assertSame(256, $response['width']);
                self::assertNull($response['loaded']);
                self::assertFileExists("{$this->dir}/{$name}.png");
                self::assertIsInt($response['pid']);
                self::assertFalse(Support::alive($response['pid']), 'the session outlived the request');
            }
        } finally {
            Support::remove($bin, $models);
        }
    }

    public function testAServeUrlKeepsTheModelAcrossRequests(): void
    {
        $bin = Support::binaryDir();
        $models = Support::temp('models');
        try {
            Support::serve(['--engine', 'fake', '--model-dir', $models], [], function (int $port) use ($bin): void {
                $options = ['binaryDir' => $bin, 'download' => false, 'url' => "http://127.0.0.1:{$port}"];
                self::assertNull($this->request($options, "{$this->dir}/first.png")['loaded']);
                self::assertSame('krea2', $this->request($options, "{$this->dir}/second.png")['loaded']);
            });
        } finally {
            Support::remove($bin, $models);
        }
    }

    /**
     * Sends one FastCGI request for `fpm/generate.php` and returns its JSON body.
     *
     * @param array<string, mixed> $options
     *
     * @return array<string, mixed>
     */
    private function request(array $options, string $out): array
    {
        $script = __DIR__ . '/fpm/generate.php';
        $params = [
            'GATEWAY_INTERFACE' => 'FastCGI/1.0',
            'REQUEST_METHOD' => 'GET',
            'SCRIPT_FILENAME' => $script,
            'SCRIPT_NAME' => '/generate.php',
            'REQUEST_URI' => '/generate.php',
            'QUERY_STRING' => '',
            'SERVER_PROTOCOL' => 'HTTP/1.1',
            'SERVER_NAME' => 'localhost',
            'SERVER_PORT' => '80',
            'REMOTE_ADDR' => '127.0.0.1',
            'GGEN_OPTIONS' => (string) json_encode($options),
            'GGEN_OUT' => $out,
        ];
        $pairs = '';
        foreach ($params as $name => $value) {
            $pairs .= self::length(\strlen($name)) . self::length(\strlen($value)) . $name . $value;
        }
        $socket = stream_socket_client("tcp://127.0.0.1:{$this->port}", $errno, $errstr, 5);
        self::assertNotFalse($socket, $errstr);
        stream_set_timeout($socket, 60);
        fwrite($socket, self::record(1, pack('nCx5', 1, 0)) . self::record(4, $pairs) . self::record(4, '') . self::record(5, ''));
        $stdout = '';
        $stderr = '';
        while (true) {
            $header = fread($socket, 8);
            self::assertIsString($header);
            self::assertSame(8, \strlen($header), 'php-fpm closed the connection: ' . file_get_contents("{$this->dir}/fpm.log"));
            $record = unpack('Cversion/Ctype/nid/nlength/Cpadding', $header);
            self::assertIsArray($record);
            $content = '';
            $remaining = $record['length'] + $record['padding'];
            while ($remaining > 0) {
                $chunk = fread($socket, $remaining);
                self::assertNotFalse($chunk);
                self::assertNotSame('', $chunk);
                $content .= $chunk;
                $remaining -= \strlen($chunk);
            }
            $content = substr($content, 0, $record['length']);
            if ($record['type'] === 6) {
                $stdout .= $content;
            } elseif ($record['type'] === 7) {
                $stderr .= $content;
            } elseif ($record['type'] === 3) {
                break;
            }
        }
        fclose($socket);
        [, $body] = explode("\r\n\r\n", $stdout, 2) + [1 => ''];
        $response = json_decode($body, true);
        self::assertIsArray($response, "{$stdout}{$stderr}" . @file_get_contents("{$this->dir}/php.log"));

        return $response;
    }

    private static function record(int $type, string $content): string
    {
        return pack('CCnnCx', 1, $type, 1, \strlen($content), 0) . $content;
    }

    private static function length(int $length): string
    {
        return $length < 128 ? \chr($length) : pack('N', $length | 0x80000000);
    }
}
