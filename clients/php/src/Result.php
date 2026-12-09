<?php

declare(strict_types=1);

namespace GGen;

/**
 * The outputs of a job by name, and `request`, the request as run, with defaults and `seed` filled in.
 *
 * @template T of array<string, Output|Images> = array<string, Output|Images>
 *
 * @implements \ArrayAccess<key-of<T>, value-of<T>>
 * @implements \IteratorAggregate<key-of<T>, value-of<T>>
 */
final class Result implements \ArrayAccess, \IteratorAggregate, \Countable
{
    /**
     * @internal
     *
     * @param T            $outputs
     * @param array<mixed> $request
     */
    public function __construct(
        private readonly array $outputs,
        public readonly array $request,
    ) {}

    /**
     * The output `name`; throws `OutOfBoundsException` when the job has none of that name.
     *
     * @template N of string
     *
     * @param N $name
     *
     * @return (N is key-of<T> ? T[N] : never)
     */
    public function get(string $name): Output|Images
    {
        if (!isset($this->outputs[$name])) {
            throw new \OutOfBoundsException("no output {$name}; the outputs are " . implode(', ', array_keys($this->outputs)));
        }

        return $this->outputs[$name];
    }

    public function has(string $name): bool
    {
        return isset($this->outputs[$name]);
    }

    /** @return list<key-of<T>> */
    public function names(): array
    {
        return array_keys($this->outputs);
    }

    /** @return T */
    public function toArray(): array
    {
        return $this->outputs;
    }

    public function offsetExists(mixed $offset): bool
    {
        return $this->has($offset);
    }

    /**
     * @template N of key-of<T>
     *
     * @param N $offset
     *
     * @return T[N]
     */
    public function offsetGet(mixed $offset): Output|Images
    {
        return $this->get((string) $offset);
    }

    public function offsetSet(mixed $offset, mixed $value): never
    {
        throw new \LogicException('a Result is read-only');
    }

    public function offsetUnset(mixed $offset): never
    {
        throw new \LogicException('a Result is read-only');
    }

    /** @return \ArrayIterator<key-of<T>, value-of<T>> */
    public function getIterator(): \ArrayIterator
    {
        return new \ArrayIterator($this->outputs);
    }

    public function count(): int
    {
        return \count($this->outputs);
    }
}
