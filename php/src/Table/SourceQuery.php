<?php

declare(strict_types=1);

namespace Halogen\Table;

use DateTimeImmutable;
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

    /**
     * The first and the last moment that a `DateFilter` asks for, for rows with a time: `[$from, $until] = $query->period('taken_at')`.
     * The days are those of the page's time zone, and a range such as the last seven days is counted from today. An open end
     * is null, as both are while the filter asks for nothing.
     *
     * @return array{DateTimeImmutable|null, DateTimeImmutable|null}
     */
    public function period(string $filter): array
    {
        $asked = $this->filters[$filter] ?? null;
        [$first, $end] = is_string($asked) ? DateFilter::period($asked, hasTime: true) : [null, null];

        return [$first, $end?->modify('-1 microsecond')];
    }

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
