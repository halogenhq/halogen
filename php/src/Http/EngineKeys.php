<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\Dialect;
use Illuminate\Container\Attributes\Scoped;
use WeakMap;

/**
 * The keys that a search engine finds, which it's asked for once in a request.
 *
 * @internal
 */
#[Scoped]
final class EngineKeys
{
    /** The most that a list reads. Past it the user refines the search. */
    public const int LIMIT = 1000;

    /** @var WeakMap<Closure, array<string, list<int|string>>> PHP reuses the ID of an engine whose table is gone. */
    private WeakMap $found;

    public function __construct()
    {
        $this->found = new WeakMap;
    }

    /**
     * @param  Closure(string, int): iterable<int|string>  $engine
     * @return list<int|string>
     */
    public function of(Closure $engine, string $search): array
    {
        return array_slice($this->read($engine, $search), 0, self::LIMIT);
    }

    /** @param Closure(string, int): iterable<int|string> $engine */
    public function isCapped(Closure $engine, string $search): bool
    {
        return count($this->read($engine, $search)) > self::LIMIT;
    }

    /**
     * @param  Closure(string, int): iterable<int|string>  $engine
     * @return list<int|string>
     */
    private function read(Closure $engine, string $search): array
    {
        // An index holds letters with their marks in one character, which some keyboards and copied text don't.
        $search = Dialect::composed($search);

        $found = $this->found[$engine] ?? [];
        $found[$search] ??= iterator_to_array($engine($search, self::LIMIT + 1), false);
        $this->found[$engine] = $found;

        return $found[$search];
    }
}
