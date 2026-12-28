<?php

declare(strict_types=1);

namespace Halogen\Records;

/** A page of the records that one user lists. */
final readonly class RecordList
{
    /**
     * @internal
     *
     * @param  list<RecordValues>  $records
     * @param  int|null  $count  How many match on every page. Null for a store that doesn't count its records.
     * @param  bool  $isCountCapped  Whether more match than the list counts.
     * @param  string|null  $next  The `cursor` that reads the next page, for an hour. Null on the last.
     */
    public function __construct(public array $records, public ?int $count, public bool $isCountCapped, public ?string $next) {}
}
