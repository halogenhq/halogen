<?php

declare(strict_types=1);

namespace Halogen\Table;

use SortDirection;

/** What a table asks its source for, without what it withholds from the user. */
final readonly class SourceQuery
{
    /**
     * @param  list<string>  $searched  The columns that the search may look in. A row found by another tells what the user doesn't see.
     * @param  array<string, SortDirection>  $sort  Each column's direction, in turn. The last is the key.
     * @param  array<string, mixed>  $filters  Each filter's value by its name, as the query string has it, or what a form filter's fields hold.
     */
    public function __construct(
        public ?string $search,
        public array $searched,
        public array $sort,
        public array $filters,
        public int $page,
        public int $perPage,
    ) {}

    /** How many rows come before the page. */
    public function offset(): int
    {
        return ($this->page - 1) * $this->perPage;
    }

    /** The most rows that a source without a total returns: the page's, and one more where another page follows. */
    public function limit(): int
    {
        return $this->perPage + 1;
    }
}
