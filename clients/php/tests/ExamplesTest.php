<?php

declare(strict_types=1);

namespace GGen\Tests;

use PHPUnit\Framework\TestCase;

final class ExamplesTest extends TestCase
{
    public function testTheLibraryApiExampleRuns(): void
    {
        if (!\function_exists('pcntl_signal')) {
            self::markTestSkipped('pcntl is not available');
        }
        $bin = Support::binaryDir();
        $models = Support::temp('models');
        $dir = Support::temp('examples');
        copy(Support::media('voice.wav'), "{$dir}/voice.wav");
        ob_start();
        try {
            Examples::run(['binaryDir' => $bin, 'modelDir' => $models, 'backend' => 'cpu', 'engine' => 'fake'], $dir);
            foreach (['teapot.png', 'speech.wav', 'teapot.webm'] as $name) {
                self::assertGreaterThan(0, filesize("{$dir}/{$name}"), $name);
            }
            self::assertStringContainsString('running', (string) ob_get_contents());
        } finally {
            ob_end_clean();
            pcntl_signal(SIGINT, SIG_DFL);
            Support::remove($bin, $models, $dir);
        }
    }
}
