<?php

declare(strict_types=1);

namespace GGen;

use GGen\Internal\Json;
use GGen\Internal\Moves;

/**
 * Frames, each an `Image` in `items`.
 *
 * @implements \IteratorAggregate<int, Image>
 */
final class Images implements \IteratorAggregate, \Countable
{
    public readonly string $name;
    public readonly string $mediaType;
    public readonly int $count;
    public readonly int $width;
    public readonly int $height;
    public readonly int|float $fps;
    /** @var list<Image> */
    public readonly array $items;

    /**
     * @internal
     *
     * @param array<mixed> $output
     */
    public function __construct(array $output, Moves $moves)
    {
        $this->name = Json::string($output, 'name');
        $this->mediaType = Json::string($output, 'mediaType');
        $this->count = Json::int($output, 'count') ?? 0;
        $this->width = Json::int($output, 'width') ?? 0;
        $this->height = Json::int($output, 'height') ?? 0;
        $this->fps = Json::number($output, 'fps');
        $items = [];
        foreach (\is_array($output['items'] ?? null) ? $output['items'] : [] as $index => $item) {
            if (!\is_array($item) || !\is_string($item['file'] ?? null)) {
                throw new GGenException('INTERNAL', "output {$this->name} has an item without a file");
            }
            $items[] = new Image([
                ...$item,
                'name' => "{$this->name}/{$index}",
                'mediaType' => $this->mediaType,
                'width' => $this->width,
                'height' => $this->height,
            ], $moves);
        }
        $this->items = $items;
    }

    /** @return \ArrayIterator<int, Image> */
    public function getIterator(): \ArrayIterator
    {
        return new \ArrayIterator($this->items);
    }

    public function count(): int
    {
        return \count($this->items);
    }
}
