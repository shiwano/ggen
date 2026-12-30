<?php

declare(strict_types=1);

namespace GGen\Tests;

use GGen\Audio;
use GGen\Cancellation;
use GGen\GGen;
use GGen\GGenException;
use GGen\Image;
use GGen\Images;
use GGen\Internal\Binary;
use GGen\Internal\Paths;
use GGen\Internal\StderrFile;
use GGen\Progress;
use GGen\Version;
use PHPUnit\Framework\TestCase;

final class GGenTest extends TestCase
{
    private const IMAGE = ['prompt' => 'A white ceramic teapot.', 'width' => 256, 'height' => 256];
    private const RAIN = ['prompt' => 'Rain.'];

    private string $bin;
    private string $models;
    private string $out;

    protected function setUp(): void
    {
        $this->bin = Support::binaryDir();
        $this->models = Support::temp('models');
        $this->out = Support::temp('out');
    }

    protected function tearDown(): void
    {
        Support::remove($this->bin, $this->models, $this->out);
    }

    private function start(bool $download = true, ?int $device = null, ?string $backend = 'cpu'): GGen
    {
        return GGen::open(binaryDir: $this->bin, modelDir: $this->models, backend: $backend, device: $device, download: $download, engine: 'fake');
    }

    /** @param callable(): mixed $body */
    private static function error(callable $body): GGenException
    {
        try {
            $body();
        } catch (GGenException $e) {
            return $e;
        }
        self::fail('no GGenException was thrown');
    }

    private static function image(GGen $ggen, array $options = [], ?string $id = null): Image
    {
        $image = $ggen->run('krea2/image.generate', [...self::IMAGE, ...$options], id: $id)['image'];
        self::assertInstanceOf(Image::class, $image);

        return $image;
    }

    public function testOutputsCanBeReadStreamedAndSavedAndUnsavedOnesGoAtClose(): void
    {
        $ggen = $this->start();
        $first = self::image($ggen, ['seed' => 1], 'kept');
        $second = self::image($ggen, ['seed' => 2]);
        $bytes = $first->bytes();
        self::assertSame($first->size, \strlen($bytes));
        $stream = $first->open();
        self::assertSame($bytes, stream_get_contents($stream));
        fclose($stream);
        $saved = "{$this->out}/nested/teapot.png";
        self::assertSame($saved, $first->save($saved));
        self::assertSame($saved, $first->file());
        self::assertSame($bytes, file_get_contents($saved));
        $again = self::image($ggen, ['seed' => 1], 'kept');
        self::assertSame($saved, $again->file());
        self::assertSame($bytes, $again->bytes());
        $moved = "{$this->out}/moved.png";
        $again->save($moved);
        self::assertSame($moved, $first->file());
        $other = self::image($ggen, ['seed' => 3]);
        $overwritten = "{$this->out}/overwritten.png";
        $other->save($overwritten);
        $first->save($overwritten);
        try {
            $other->file();
            self::fail('an overwritten output was returned');
        } catch (\RuntimeException $e) {
            self::assertStringContainsString('overwritten', $e->getMessage());
        }
        $cwd = (string) getcwd();
        chdir($this->out);
        try {
            self::assertSame(getcwd() . '/relative.png', self::image($ggen)->save('sub/../relative.png'));
        } finally {
            chdir($cwd);
        }
        $unsaved = $second->file();
        $ggen->close();
        self::assertFileDoesNotExist($unsaved);
    }

    public function testAJobAndItsUnsavedOutputsGoAfterOutputTtl(): void
    {
        $ggen = GGen::open(binaryDir: $this->bin, modelDir: $this->models, backend: 'cpu', engine: 'fake', outputTtl: 2);
        $kept = self::image($ggen, id: 'kept');
        $saved = $kept->save("{$this->out}/teapot.png");
        $unsaved = self::image($ggen, id: 'unsaved')->file();
        $deadline = microtime(true) + 30;
        while (is_file($unsaved)) {
            self::assertLessThan($deadline, microtime(true));
            usleep(50_000);
            clearstatcache();
        }
        self::assertSame($saved, $kept->file());
        self::assertFileExists($saved);
        self::assertNotSame($saved, self::image($ggen, id: 'kept')->file());
        $ggen->close();
    }

    public function testProgressReportsStatusAndFraction(): void
    {
        $ggen = $this->start();
        $seen = [];
        $result = $ggen->run('krea2/image.generate', [...self::IMAGE, 'steps' => 40], onProgress: static function (Progress $p) use (&$seen): void {
            $seen[] = $p;
        });
        self::assertSame(256, $result['image']->width ?? null);
        self::assertSame('queued', $seen[0]->status);
        self::assertNotEmpty(array_filter($seen, static fn(Progress $p): bool => $p->status === 'running' && \is_float($p->fraction)));
        $speech = $ggen->run('qwen3_tts/audio.speech', ['prompt' => 'Hello.', 'references' => [['audio' => new \SplFileInfo(Support::media('voice.wav'))]]]);
        self::assertInstanceOf(Audio::class, $speech['audio']);
        self::assertSame(1, $speech['audio']->channels);
        self::assertSame('qwen3_tts/audio.speech', $speech->request['kind']);
        $ggen->close();
    }

    public function testACancelledJobThrowsCancelledAndTheSessionGoesOn(): void
    {
        $ggen = $this->start();
        $cancellation = new Cancellation();
        $error = self::error(static fn() => $ggen->run('stable_audio/audio.generate', [...self::RAIN, 'steps' => 1000], onProgress: static function (Progress $p) use ($cancellation): void {
            if ($p->fraction !== null) {
                $cancellation->cancel();
            }
        }, cancellation: $cancellation));
        self::assertSame('CANCELLED', $error->errorCode);
        $already = self::error(static fn() => $ggen->run('krea2/image.generate', self::IMAGE, cancellation: $cancellation));
        self::assertSame('CANCELLED', $already->errorCode);
        self::image($ggen);
        $ggen->close();
    }

    public function testAJobCancelledBeforeItIsSubmittedIsNotSent(): void
    {
        $ggen = $this->start();
        self::image($ggen, id: 'done');
        $cancellation = new Cancellation();
        $cancellation->cancel();
        $error = self::error(static fn() => $ggen->run('krea2/image.generate', self::IMAGE, id: 'done', cancellation: $cancellation));
        self::assertSame('CANCELLED', $error->errorCode);
        $ggen->close();
    }

    public function testARelativeMediaPathIsResolvedAgainstTheDirectoryAtTheCall(): void
    {
        $ggen = $this->start();
        $cwd = (string) getcwd();
        chdir($this->out);
        try {
            copy(Support::media('voice.wav'), 'voice.wav');
            $speech = $ggen->run('qwen3_tts/audio.speech', ['prompt' => 'Hello.', 'references' => [['audio' => 'voice.wav']]]);
            self::assertInstanceOf(Audio::class, $speech['audio']);
        } finally {
            chdir($cwd);
            $ggen->close();
        }
    }

    public function testASessionWhosePipesAreAboveFdSetsizeFailsInsteadOfWaiting(): void
    {
        $files = [];
        try {
            for ($i = 0; $i < 1100; ++$i) {
                $file = @fopen(__FILE__, 'r');
                if ($file === false) {
                    self::markTestSkipped('the descriptor limit is below 1100');
                }
                $files[] = $file;
            }
            $started = microtime(true);
            $error = self::error(fn() => $this->start());
            self::assertSame('PROCESS_EXITED', $error->errorCode);
            self::assertStringContainsString('FD_SETSIZE', $error->getMessage());
            self::assertLessThan(30, microtime(true) - $started);
        } finally {
            foreach ($files as $file) {
                fclose($file);
            }
        }
    }

    public function testAJobCancelledFromASignalHandler(): void
    {
        if (!\function_exists('pcntl_signal') || !\function_exists('posix_kill')) {
            self::markTestSkipped('pcntl and posix are not available');
        }
        $ggen = $this->start();
        $cancellation = new Cancellation();
        $async = pcntl_async_signals(true);
        pcntl_signal(SIGUSR1, static fn() => $cancellation->cancel());
        try {
            $error = self::error(static fn() => $ggen->run('stable_audio/audio.generate', [...self::RAIN, 'steps' => 1000], onProgress: static function (Progress $p): void {
                if ($p->status === 'running') {
                    posix_kill(getmypid(), SIGUSR1);
                }
            }, cancellation: $cancellation));
            self::assertSame('CANCELLED', $error->errorCode);
        } finally {
            pcntl_signal(SIGUSR1, SIG_DFL);
            pcntl_async_signals($async);
            $ggen->close();
        }
    }

    public function testACallbackThatThrowsCancelsItsJobAndTheExceptionIsRethrown(): void
    {
        $ggen = $this->start();
        try {
            $ggen->run('stable_audio/audio.generate', [...self::RAIN, 'steps' => 1000], onProgress: static function (Progress $p): void {
                if ($p->fraction !== null) {
                    throw new \DomainException('callback');
                }
            });
            self::fail('the callback exception was not rethrown');
        } catch (\DomainException $e) {
            self::assertSame('callback', $e->getMessage());
        }
        self::image($ggen);
        $ggen->close();
    }

    public function testAnExceptionWhileWaitingCancelsTheJob(): void
    {
        if (!\function_exists('pcntl_alarm')) {
            self::markTestSkipped('pcntl is not available');
        }
        $ggen = $this->start();
        $async = pcntl_async_signals(true);
        pcntl_signal(SIGALRM, static fn() => throw new \DomainException('alarm'));
        try {
            pcntl_alarm(1);
            try {
                $ggen->run('stable_audio/audio.generate', [...self::RAIN, 'steps' => 1000], id: 'interrupted');
                self::fail('the alarm did not interrupt the wait');
            } catch (\DomainException $e) {
                self::assertSame('alarm', $e->getMessage());
            }
        } finally {
            pcntl_alarm(0);
            pcntl_signal(SIGALRM, SIG_DFL);
            pcntl_async_signals($async);
        }
        $conflict = self::error(static fn() => $ggen->run('stable_audio/audio.generate', ['prompt' => 'Wind.', 'steps' => 1000], id: 'interrupted'));
        self::assertSame('JOB_CONFLICT', $conflict->errorCode);
        $error = self::error(static fn() => $ggen->run('stable_audio/audio.generate', [...self::RAIN, 'steps' => 1000], id: 'interrupted'));
        self::assertSame('CANCELLED', $error->errorCode);
        self::image($ggen);
        $ggen->close();
    }

    public function testWaitingInACallbackIsRefusedAndLeavesTheSessionOpen(): void
    {
        $ggen = $this->start();
        foreach ([
            static fn() => self::image($ggen, id: 'nested'),
            static fn() => $ggen->health(),
            static fn() => $ggen->close(),
        ] as $wait) {
            try {
                $ggen->run('krea2/image.generate', self::IMAGE, onProgress: static function (Progress $p) use ($wait): void {
                    if ($p->status === 'running') {
                        $wait();
                    }
                });
                self::fail('waiting in a callback was not refused');
            } catch (\LogicException $e) {
                self::assertStringContainsString('callback', $e->getMessage());
            }
            self::assertFalse($ggen->isClosed());
        }
        self::image($ggen, id: 'nested');
        $ggen->close();
    }

    public function testCloseEndsTheProcessAndLaterCallsFail(): void
    {
        $ggen = $this->start();
        $pid = $ggen->pid();
        $ggen->close();
        self::assertTrue($ggen->isClosed());
        self::assertFalse(Support::alive($pid));
        $ggen->close();
        self::assertSame('PROCESS_EXITED', self::error(static fn() => $ggen->health())->errorCode);
        self::assertSame('PROCESS_EXITED', self::error(static fn() => self::image($ggen))->errorCode);
    }

    public function testDroppingTheObjectEndsTheProcess(): void
    {
        $ggen = $this->start();
        $pid = $ggen->pid();
        unset($ggen);
        gc_collect_cycles();
        self::assertFalse(Support::alive($pid));
    }

    public function testAProcessThatDiedFailsJobsWithProcessExitedAndItsStderr(): void
    {
        if (!\function_exists('posix_kill')) {
            self::markTestSkipped('posix is not available');
        }
        $ggen = $this->start();
        $running = self::error(static fn() => $ggen->run('stable_audio/audio.generate', [...self::RAIN, 'steps' => 1000], onProgress: static function (Progress $p) use ($ggen): void {
            if ($p->fraction !== null) {
                posix_kill($ggen->pid(), SIGKILL);
            }
        }));
        $after = self::error(static fn() => self::image($ggen));
        foreach ([$running, $after] as $error) {
            self::assertSame('PROCESS_EXITED', $error->errorCode);
            self::assertIsString($error->stderr);
            self::assertStringContainsString('exited with signal 9', $error->getMessage());
        }
        $ggen->close();
    }

    public function testAJobIdThatIsNotUtf8IsRefusedBeforeSending(): void
    {
        $ggen = $this->start();
        $error = self::error(static fn() => self::image($ggen, id: "\xff"));
        self::assertSame(['INPUT_INVALID', 'id'], [$error->errorCode, $error->field]);
        self::image($ggen);
        $ggen->close();
    }

    public function testInputsThatAreNotUtf8AreRefusedBeforeSending(): void
    {
        $ggen = $this->start();
        $error = self::error(static fn() => $ggen->run('krea2/image.generate', ['prompt' => "\xff"] + self::IMAGE));
        self::assertSame('INPUT_INVALID', $error->errorCode);
        self::image($ggen);
        $ggen->close();
    }

    public function testARequestOverTheSessionLineLimitIsRefusedBeforeSending(): void
    {
        $ggen = $this->start();
        $error = self::error(static fn() => $ggen->run('krea2/image.generate', ['prompt' => str_repeat('a', 17 << 20)] + self::IMAGE));
        self::assertSame('PAYLOAD_TOO_LARGE', $error->errorCode);
        self::image($ggen);
        $ggen->close();
    }

    public function testEmptyFormatsAreSentAsAnObject(): void
    {
        $ggen = $this->start();
        $result = $ggen->run('krea2/image.generate', self::IMAGE, [], []);
        self::assertSame(['image'], $result->names());
        self::assertTrue(isset($result['image']));
        self::assertFalse(isset($result['audio']));
        self::assertCount(1, $result);
        $this->expectException(\OutOfBoundsException::class);
        try {
            $result->get('audio');
        } finally {
            $ggen->close();
        }
    }

    public function testFramesAreImagesWithItems(): void
    {
        $ggen = $this->start();
        $inputs = ['prompt' => 'Steam.', 'width' => 64, 'height' => 64];
        $frames = $ggen->run('ltx2/video.generate', [...$inputs, 'length' => 9], ['images' => 'png'])['frames'];
        self::assertInstanceOf(Images::class, $frames);
        self::assertCount(9, $frames);
        self::assertSame('frames/0', $frames->items[0]->name);
        self::assertSame('audio/ogg', $ggen->run('ltx2/video.generate', [...$inputs, 'length' => 9], ['audio' => 'ogg'])['audio']->mediaType);
        $ggen->close();
    }

    public function testBundleTakesBinaryDirAndBackendsTogether(): void
    {
        foreach ([[['binaryDir' => $this->out], 'backends'], [['backends' => ['cpu']], 'binaryDir']] as [$options, $field]) {
            $error = self::error(static fn() => GGen::bundle(...$options));
            self::assertSame('INPUT_INVALID', $error->errorCode);
            self::assertSame($field, $error->field);
        }
    }

    public function testDownloadFalseFetchesNoWeights(): void
    {
        $ggen = $this->start(download: false);
        self::assertSame('MODEL_UNAVAILABLE', self::error(static fn() => self::image($ggen))->errorCode);
        $ggen->close();
    }

    public function testDeviceSelectsTheIndexOfADeviceOfTheBackend(): void
    {
        $this->start(device: 0)->close();
        $error = self::error(fn() => $this->start(device: 1));
        self::assertStringContainsString('unavailable device index', $error->getMessage());
    }

    public function testOptionsOfALocalSessionAreRefusedWithUrlAndApiKeyWithoutIt(): void
    {
        $relay = self::error(fn() => GGen::open(modelDir: $this->models, binaryDir: $this->bin, backend: 'cpu', device: 1, url: 'http://127.0.0.1:1'));
        self::assertSame(
            ['INPUT_INVALID', 'modelDir', 'modelDir, backend, device: only without url'],
            [$relay->errorCode, $relay->field, $relay->getMessage()],
        );
        $local = self::error(fn() => GGen::open(binaryDir: $this->bin, apiKey: 'secret'));
        self::assertSame(['INPUT_INVALID', 'apiKey'], [$local->errorCode, $local->field]);
    }

    public function testAnEmptyApiKeyIsRefused(): void
    {
        $open = self::error(fn() => GGen::open(binaryDir: $this->bin, url: 'http://127.0.0.1:1', apiKey: ''));
        self::assertSame(['INPUT_INVALID', 'apiKey'], [$open->errorCode, $open->field]);
        $serve = self::error(fn() => GGen::serve(binaryDir: $this->bin, engine: 'fake', apiKey: ''));
        self::assertSame(['INPUT_INVALID', 'apiKey'], [$serve->errorCode, $serve->field]);
    }

    public function testAnUnknownBackendIsRefused(): void
    {
        $error = self::error(fn() => $this->start(backend: 'opengl'));
        self::assertSame(['INPUT_INVALID', 'backend'], [$error->errorCode, $error->field]);
    }

    public function testHealthReportsTheDeviceAndTheLoadedModel(): void
    {
        $ggen = $this->start();
        self::assertSame('cpu', $ggen->backend);
        $idle = $ggen->health();
        self::assertSame('cpu', $idle['backend']);
        self::assertSame(0, $idle['device']);
        self::assertNull($idle['loaded'] ?? null);
        self::image($ggen);
        self::assertSame('krea2', $ggen->health()['loaded']['family'] ?? null);
        $ggen->close();
    }

    public function testAMissingBinaryWithDownloadFalseIsBinaryUnavailable(): void
    {
        $empty = Support::temp('empty');
        try {
            foreach (['cpu', 'auto'] as $backend) {
                $error = self::error(static fn() => GGen::open(binaryDir: $empty, backend: $backend, download: false));
                self::assertSame('BINARY_UNAVAILABLE', $error->errorCode);
            }
        } finally {
            Support::remove($empty);
        }
    }

    public function testABinaryDirThatIsAFileIsBinaryUnavailable(): void
    {
        $file = "{$this->out}/file";
        file_put_contents($file, '');
        self::assertSame('BINARY_UNAVAILABLE', self::error(static fn() => GGen::open(binaryDir: $file, backend: 'cpu'))->errorCode);
    }

    public function testABinaryThatExitsAtStartIsProcessExitedWithItsStderr(): void
    {
        $dir = Support::temp('exits');
        try {
            $bin = "{$dir}/" . Version::SERVER . '/' . Binary::platform() . '-cpu/bin';
            mkdir($bin, 0o777, true);
            file_put_contents("{$bin}/ggen", "#!/bin/sh\n[ \"\$1\" = --version ] && { echo \"ggen " . Version::SERVER . "\"; exit; }\necho broken >&2\nexit 3\n");
            chmod("{$bin}/ggen", 0o755);
            $error = self::error(static fn() => GGen::open(binaryDir: $dir, backend: 'cpu'));
            self::assertSame('PROCESS_EXITED', $error->errorCode);
            self::assertStringContainsString('exited with 3', $error->getMessage());
            self::assertSame("broken\n", $error->stderr);
        } finally {
            Support::remove($dir);
        }
    }

    public function testASessionThatFailsToStartReportsItsError(): void
    {
        $port = Support::freePort();
        self::error(fn() => GGen::open(binaryDir: $this->bin, url: "http://127.0.0.1:{$port}"));
        $this->addToAssertionCount(1);
    }

    public function testUrlRelaysJobsToAServerWithTheApiKey(): void
    {
        Support::serve(['--engine', 'fake', '--model-dir', $this->models], ['GGEN_API_KEY' => 'secret'], function (int $port): void {
            $url = "http://127.0.0.1:{$port}";
            $ggen = GGen::open(binaryDir: $this->bin, download: false, url: $url, apiKey: 'secret');
            self::assertSame(256, self::image($ggen)->height);
            self::assertSame('krea2', $ggen->health()['loaded']['family'] ?? null);
            $ggen->close();
            self::error(fn() => GGen::open(binaryDir: $this->bin, url: $url, apiKey: 'wrong'));
        });
    }

    public function testTheCallersApiKeyIsNotPassedOn(): void
    {
        putenv('GGEN_API_KEY=secret');
        try {
            $open = GGen::serve(binaryDir: $this->bin, modelDir: $this->models, backend: 'cpu', engine: 'fake');
            try {
                GGen::open(binaryDir: $this->bin, url: $open->url)->close();
            } finally {
                $open->close();
            }
            $keyed = GGen::serve(binaryDir: $this->bin, modelDir: $this->models, backend: 'cpu', engine: 'fake', apiKey: 'secret');
            try {
                self::assertSame('UNAUTHORIZED', self::error(fn() => GGen::open(binaryDir: $this->bin, url: $keyed->url))->errorCode);
            } finally {
                $keyed->close();
            }
        } finally {
            putenv('GGEN_API_KEY');
        }
    }

    public function testServeStartsAServerThatUrlRelaysToAndCloseEndsIt(): void
    {
        $server = GGen::serve(binaryDir: $this->bin, modelDir: $this->models, backend: 'cpu', engine: 'fake', host: '0.0.0.0', apiKey: 'secret');
        try {
            self::assertSame(['cpu', '0.0.0.0'], [$server->backend, $server->host]);
            self::assertSame("http://127.0.0.1:{$server->port}", $server->url);
            $ggen = GGen::open(binaryDir: $this->bin, url: $server->url, apiKey: 'secret');
            self::assertSame(256, self::image($ggen)->height);
            $ggen->close();
        } finally {
            $server->close();
        }
        $server->wait();
        self::assertTrue($server->isClosed());
        self::assertFalse(Support::alive($server->pid()));
    }

    public function testAServerThatFailsToStartReportsItsError(): void
    {
        $error = self::error(fn() => GGen::serve(binaryDir: $this->bin, backend: 'cpu', engine: 'fake', host: 'localhost'));
        self::assertSame('PROCESS_EXITED', $error->errorCode);
        self::assertStringContainsString('localhost', (string) $error->stderr);
    }

    public function testAServerWhoseFirstLineIsNotTheListeningEventIsProcessExited(): void
    {
        if (Paths::windows()) {
            self::markTestSkipped('the fake binary is a shell script');
        }
        $dir = Support::temp('null');
        try {
            $bin = "{$dir}/" . Version::SERVER . '/' . Binary::platform() . '-cpu/bin';
            mkdir($bin, 0o777, true);
            file_put_contents("{$bin}/ggen", "#!/bin/sh\n[ \"\$1\" = --version ] && { echo \"ggen " . Version::SERVER . "\"; exit; }\necho null\nexec sleep 60\n");
            chmod("{$bin}/ggen", 0o755);
            self::assertSame('PROCESS_EXITED', self::error(static fn() => GGen::serve(binaryDir: $dir, backend: 'cpu'))->errorCode);
        } finally {
            Support::remove($dir);
        }
    }

    public function testTheStderrFileIsBoundedAndKeepsItsTail(): void
    {
        $file = StderrFile::create('ggen');
        $path = stream_get_meta_data($file->descriptor())['uri'] ?? '';
        try {
            $script = 'foreach (range(0, 2) as $i) { fgets(STDIN); fwrite(STDERR, str_repeat((string) $i, 1 << $argv[1]) . "end{$i}\n"); echo "\n"; }';
            $process = proc_open([\PHP_BINARY, '-r', $script, '--', '20'], [0 => ['pipe', 'r'], 1 => ['pipe', 'w'], 2 => $file->descriptor()], $pipes);
            self::assertIsResource($process);
            foreach (range(0, 2) as $i) {
                fwrite($pipes[0], "\n");
                fgets($pipes[1]);
                self::assertStringEndsWith("{$i}end{$i}\n", $file->tail());
                $file->trim();
                clearstatcache();
                self::assertSame(0, filesize($path));
                self::assertSame(16 * 1024, \strlen($file->tail()));
                self::assertStringEndsWith("{$i}end{$i}\n", $file->tail());
            }
            proc_close($process);
        } finally {
            $file->remove();
        }
        self::assertFileDoesNotExist($path);
    }

    public function testAServerThatExitsOnItsOwnFailsWait(): void
    {
        if (!\function_exists('posix_kill')) {
            self::markTestSkipped('posix is not available');
        }
        $server = GGen::serve(binaryDir: $this->bin, modelDir: $this->models, backend: 'cpu', engine: 'fake');
        posix_kill($server->pid(), SIGKILL);
        $error = self::error(static fn() => $server->wait());
        self::assertSame('PROCESS_EXITED', $error->errorCode);
        self::assertStringContainsString('exited with signal 9', $error->getMessage());
    }

    public function testAnUnknownKindIsRejected(): void
    {
        $ggen = $this->start();
        self::assertNotSame('', self::error(static fn() => $ggen->run('constructor', self::IMAGE))->errorCode);
        $ggen->close();
    }

    public function testAnErrorEventWhoseErrorIsNotAnObjectIsInternal(): void
    {
        $error = GGenException::fromDetail('oops', []);
        self::assertSame(['INTERNAL', 'an error event without an error', []], [$error->errorCode, $error->getMessage(), $error->log]);
    }
}
