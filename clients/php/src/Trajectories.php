<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;

/** Trajectories as JSON. */
final class Trajectories extends Output
{
    /** The parsed contents of the file. */
    public function read(): TrajectoriesContent
    {
        $content = Json::decode($this->bytes());
        if ($content === null) {
            throw new \RuntimeException("{$this->file()}: not trajectories");
        }

        return new TrajectoriesContent(
            Json::float($content, 'fps') ?? 0.0,
            array_values(array_map(self::trajectory(...), \is_array($content['trajectories'] ?? null) ? $content['trajectories'] : [])),
        );
    }

    private static function trajectory(mixed $trajectory): Trajectory
    {
        $trajectory = \is_array($trajectory) ? $trajectory : [];

        return new Trajectory(
            array_values(array_map(self::point(...), \is_array($trajectory['positions'] ?? null) ? $trajectory['positions'] : [])),
        );
    }

    private static function point(mixed $point): TrackedPoint
    {
        $point = \is_array($point) ? $point : [];

        return new TrackedPoint(
            Json::float($point, 'x') ?? 0.0,
            Json::float($point, 'y') ?? 0.0,
            ($point['visible'] ?? null) === true,
        );
    }
}
