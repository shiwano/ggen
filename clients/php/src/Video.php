<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;
use GGen\Internal\Moves;

/** `count` is the number of frames; `audio` is the audio track, or null. */
final class Video extends Output
{
    public readonly int $width;
    public readonly int $height;
    public readonly int|float $fps;
    public readonly int $count;
    public readonly ?AudioTrack $audio;

    /**
     * @internal
     *
     * @param array<mixed> $output
     */
    public function __construct(array $output, Moves $moves)
    {
        parent::__construct($output, $moves);
        $this->width = Json::int($output, 'width') ?? 0;
        $this->height = Json::int($output, 'height') ?? 0;
        $this->fps = Json::number($output, 'fps');
        $this->count = Json::int($output, 'count') ?? 0;
        $audio = $output['audio'] ?? null;
        $this->audio = \is_array($audio)
            ? new AudioTrack(Json::int($audio, 'sampleRate') ?? 0, Json::int($audio, 'channels') ?? 0)
            : null;
    }
}
