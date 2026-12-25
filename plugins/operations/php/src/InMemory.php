<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Table\SourceQuery;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;
use SortDirection;

/** Pages records that no query reads. */
final class InMemory
{
    /**
     * @template TRecord of Model
     *
     * @param  Collection<int, TRecord>  $records
     * @param  list<string>  $searched
     * @return array{Collection<int, TRecord>, int} The page's records, and how many the query matches.
     */
    public static function page(Collection $records, SourceQuery $query, array $searched): array
    {
        if ($query->search !== null) {
            $records = collect(array_filter(
                $records->all(),
                fn (Model $record): bool => array_any($searched, fn (string $column): bool => Str::contains((string) $record->getAttribute($column), $query->search, ignoreCase: true)),
            ));
        }
        $order = array_map(
            fn (string $column, SortDirection $direction): array => [$column, $direction === SortDirection::Descending ? 'desc' : 'asc'],
            array_keys($query->sort),
            array_values($query->sort),
        );

        return [$records->sortBy($order)->slice($query->offset(), $query->perPage), $records->count()];
    }
}
