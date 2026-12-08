<?php

declare(strict_types=1);

namespace GGen\Tests;

use GGen\Cancellation;
use GGen\GGen;
use GGen\Progress;

/** The PHP example of LIBRARY_API.md, with its files in `dir`. */
final class Examples
{
    /** @param array<string, mixed> $options */
    public static function run(array $options, string $dir): void
    {
        $at = static fn(string $name): string => "{$dir}/{$name}";

        $ggen = GGen::open(...$options);

        $result = $ggen->generate(
            'krea2/image.generate',
            inputs: ['prompt' => 'A white ceramic teapot.', 'width' => 1280, 'height' => 720],
            params: ['seed' => 1234567],
        );
        $result['image']->save($at('teapot.png'));

        $result = $ggen->generate(
            'qwen3_tts/audio.speech',
            inputs: ['prompt' => 'How are you today?', 'audios' => [$at('voice.wav')], 'referenceText' => 'Good morning.'],
        );
        $result['audio']->save($at('speech.wav'));

        $cancellation = new Cancellation();
        pcntl_async_signals(true);
        pcntl_signal(SIGINT, fn() => $cancellation->cancel());
        $result = $ggen->generate(
            'ltx2/video.generate',
            inputs: ['prompt' => 'Steam rises from the spout.', 'images' => [$at('teapot.png')], 'width' => 768, 'height' => 448],
            onProgress: fn(Progress $p) => print("{$p->status} {$p->stage} {$p->completed}/{$p->total}\n"),
            cancellation: $cancellation,
        );
        $result['video']->save($at('teapot.webm'));

        $ggen->close();
    }
}
