<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;
use GGen\Internal\Moves;

final class Video extends Output
{
    /** Number of frames. */
    public readonly int $count;
    public readonly int $width;
    public readonly int $height;
    public readonly int|float $fps;
    public readonly ?AudioTrack $audio;

    /**
     * @internal
     *
     * @param array<mixed> $output
     */
    public function __construct(array $output, Moves $moves)
    {
        parent::__construct($output, $moves);
        $this->count = Json::int($output, 'count') ?? 0;
        $this->width = Json::int($output, 'width') ?? 0;
        $this->height = Json::int($output, 'height') ?? 0;
        $this->fps = Json::number($output, 'fps');
        $this->audio = \is_array($output['audio'] ?? null) ? AudioTrack::from($output['audio']) : null;
    }
}
