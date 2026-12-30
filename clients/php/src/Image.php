<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;
use GGen\Internal\Moves;

final class Image extends Output
{
    public readonly int $width;
    public readonly int $height;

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
    }
}
