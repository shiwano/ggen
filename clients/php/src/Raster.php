<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;
use GGen\Internal\Moves;

/** Float32 values without a header, `channels` per pixel, row by row from the top left; for video, frame after frame. */
final class Raster extends Output
{
    public readonly int $width;
    public readonly int $height;
    public readonly int $channels;
    /** @var 'float32' */
    public readonly string $dtype;
    /** @var 'little' */
    public readonly string $byteOrder;
    /** @var 'hwc' */
    public readonly string $layout;
    /** The number of frames. Present for video. */
    public readonly ?int $count;
    /** Present for video. */
    public readonly int|float|null $fps;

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
        $this->channels = Json::int($output, 'channels') ?? 0;
        $this->dtype = 'float32';
        $this->byteOrder = 'little';
        $this->layout = 'hwc';
        $this->count = Json::int($output, 'count');
        $this->fps = isset($output['fps']) ? Json::number($output, 'fps') : null;
    }
}
