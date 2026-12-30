<?php

declare(strict_types=1);

// Generated from openapi.json by scripts/generate.php.

namespace GGen;

use GGen\Internal\Json;
use GGen\Internal\Moves;

final class Audio extends Output
{
    public readonly int $sampleRate;
    public readonly int $channels;

    /**
     * @internal
     *
     * @param array<mixed> $output
     */
    public function __construct(array $output, Moves $moves)
    {
        parent::__construct($output, $moves);
        $this->sampleRate = Json::int($output, 'sampleRate') ?? 0;
        $this->channels = Json::int($output, 'channels') ?? 0;
    }
}
