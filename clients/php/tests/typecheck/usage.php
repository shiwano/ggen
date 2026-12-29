<?php

declare(strict_types=1);

// Checked by PHPStan, not run: the generated types type each kind's request and outputs.

use GGen\GGen;
use GGen\Kinds;
use GGen\Provision;
use GGen\Runpod;

/** @phpstan-import-type Krea2ImageGenerateParams from Kinds */
final class Usage
{
    /** @param Krea2ImageGenerateParams $params */
    public static function run(GGen $ggen, array $params): int
    {
        $image = $ggen->run('krea2/image.generate', ['prompt' => 'A teapot.', 'width' => 1280, 'height' => 720], $params);
        $image['image']->save('teapot.png');
        $width = $image->get('image')->width;
        foreach ($image as $output) {
            echo $output->name;
        }

        $speech = $ggen->run(
            'qwen3_tts/audio.speech',
            inputs: ['prompt' => 'Hello.', 'references' => [['audio' => 'voice.wav'], ['audio' => new SplFileInfo('voice2.wav')]]],
            formats: ['audio' => 'ogg'],
        );
        $rate = $speech['audio']->sampleRate;
        $transcript = $ggen->run('qwen3_asr/audio.transcribe', inputs: ['audios' => ['speech.wav']], params: ['language' => 'ja'])['transcript']->read();
        foreach ($transcript->spans as $span) {
            echo $span->text, $span->end - $span->start;
        }
        $beats = $ggen->run('beat_this/audio.beats', inputs: ['audios' => ['music.wav']])['beats']->read();
        echo \count($beats->downbeats), $beats->beats[0] ?? 0.0;
        $estimate = $ggen->run('moge3/image.geometry', inputs: ['images' => ['room.png']]);
        echo $estimate['depth']->channels, $estimate['depth']->byteOrder, $estimate['intrinsics']->read()->matrix[0][0] ?? 0.0;
        $vector = $ggen->run('siglip2/image.embed', inputs: ['images' => ['room.png']])['embedding']->read()->vector;
        echo \count($vector);
        foreach ($ggen->run('rf_detr/image.detect', inputs: ['images' => ['room.png']])['detections']->read()->detections as $detection) {
            echo $detection->label, $detection->score;
            $ggen->run('sam/image.segment', inputs: ['images' => ['room.png']], params: ['box' => $detection->box]);
        }
        $cuts = $ggen->run('transnet2/video.shots', inputs: ['videos' => ['clip.webm']])['shots']->read();
        echo $cuts->fps;
        foreach ($cuts->shots as $shot) {
            echo $shot->start, $shot->end;
        }
        $followed = $ggen->run('rf_detr/video.track', inputs: ['videos' => ['clip.webm']])['tracks']->read();
        foreach ($followed->tracks as $track) {
            echo $track->id, $track->label, $track->boxes[0]->frame, $track->boxes[0]->box['x0'];
        }
        $people = $ggen->run('rtmw/image.pose', inputs: ['images' => ['room.png']], params: ['boxes' => [['x0' => 0, 'y0' => 0, 'x1' => 8, 'y1' => 8]]]);
        echo $people['image']->width, $people['poses']->read()->poses[0]->keypoints[0]->score;
        foreach ($ggen->run('yunet/image.detect_face', inputs: ['images' => ['room.png']])['faces']->read()->faces as $face) {
            echo $face->box['x0'], $face->landmarks[0]->x, $face->score;
        }
        echo $ggen->run('git/image.caption', inputs: ['images' => ['room.png']])['caption']->read()->text;
        foreach ($ggen->run('videomae/video.classify', inputs: ['videos' => ['clip.webm']])['classes']->read()->classes as $class) {
            echo $class->label, $class->score;
        }
        $moved = $ggen->run('cotracker3/video.track_points', inputs: ['videos' => ['clip.webm'], 'points' => [['x' => 4, 'y' => 8]]])['trajectories']->read();
        echo $moved->fps, $moved->trajectories[0]->positions[0]->x, $moved->trajectories[0]->positions[0]->visible;
        $scene = $ggen->run('depth_anything3:video/video.reconstruct', inputs: ['videos' => ['clip.webm']]);
        echo $scene['points']->count, $scene['cameras']->read()->cameras[0]->extrinsics[0][3] ?? 0.0;
        $mask = $ggen->run('sam/image.segment', inputs: ['images' => ['room.png']], params: [
            'points' => [['x' => 4, 'y' => 2, 'foreground' => false]],
            'box' => ['x0' => 0, 'y0' => 0, 'x1' => 8, 'y1' => 8],
        ]);
        $width = $mask['mask']->width;

        $steam = ['prompt' => 'Steam.', 'width' => 768, 'height' => 448];
        $video = $ggen->run('ltx2/video.generate', inputs: $steam, params: ['length' => 49]);
        $channels = $video['video']->audio?->channels;
        $frames = $ggen->run('ltx2/video.generate', inputs: $steam, formats: ['images' => 'png']);
        $frames['frames']->items[0]->save('frame.png');
        $frame = $ggen->run('ltx2/video.generate', inputs: $steam, formats: ['image' => 'png', 'frame' => 3]);
        $frame['image']->save('frame.png');
        $beside = $ggen->run('ltx2/video.generate', inputs: $steam, formats: ['video' => 'webm', 'frames' => [0, -1]]);
        $rate += $beside['video']->count + count($beside['frames']->items);
        $audio = $ggen->run('ltx2/video.generate', inputs: $steam, formats: ['audio' => 'ogg']);
        $rate += $audio['audio']->sampleRate;
        $values = $ggen->run('video_depth_anything/video.geometry', inputs: ['videos' => [['path' => 'clip.webm']]], formats: ['raster' => 'f32']);
        $rate += $values['depth']->count ?? 0;
        $named = $ggen->run('sam3_1/video.segment', inputs: ['videos' => [['path' => 'clip.webm']], 'prompt' => 'cup'], formats: ['images' => 'png']);
        $rate += count($named['frames']->items) + $named['tracks']->size;
        $either = $ggen->run('ltx2/video.generate', inputs: $steam, formats: getenv('FRAMES') !== false ? ['images' => 'png'] : ['video' => 'webm']);
        if ($either->has('frames')) {
            $count = $either->get('frames')->count;
        }
        if (isset($either['video'])) {
            $count = $either['video']->count;
        }

        $ref = $ggen->run('minimax_h3:ref2va/video.generate', inputs: [
            'prompt' => 'A dance.',
            'width' => 768,
            'height' => 448,
            'videos' => ['clip.webm', ['frames' => ['a.png', 'b.png'], 'fps' => 24, 'audio' => 'a.wav']],
            'guideImages' => [['frame' => 0, 'path' => 'first.png']],
        ]);
        $count = ($count ?? 0) + $ref['video']->count;

        $ggen->fetch('krea2/image.generate', components: ['diffusionModel' => ['loras' => [['file' => 'style.safetensors', 'strength' => 0.8]]]]);

        return $width + $rate + ($channels ?? 0) + $count;
    }

    public static function bundle(): void
    {
        GGen::bundle(
            models: ['krea2/image.generate', ['kind' => 'qwen3_tts/audio.speech', 'components' => []]],
            platform: 'windows-x86_64',
            backends: ['vulkan', 'cpu'],
            binaryDir: 'dist/ggen',
            modelDir: 'dist/models',
        );
    }

    public static function runpod(): string
    {
        $ggen = GGen::open(
            runpod: new Runpod(gpu: ['NVIDIA A40', 'NVIDIA L40S'], name: 'my-app', unusedTimeout: 120),
            apiKey: 'ggen_secret',
            onProvision: static function (Provision $p): void {
                echo $p->status, $p->elapsedMs;
            },
        );
        $ggen->close();
        $names = array_map(static fn($i): string => $i->name . $i->url . ($i->jobs ?? 0), GGen::instances());
        $stopped = GGen::stopInstances(names: ['my-app'], force: true);

        return implode(',', $names) . $stopped[0]->gpu;
    }
}
