<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Sql;
use Halogen\Eloquent\Trash;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/**
 * Puts the closest of the records that a search finds first.
 *
 * @internal
 */
final class SearchRanking
{
    /**
     * Orders by whether a column is the whole search, then by whether one starts with it.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<Model>  $query
     * @param  list<Column<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @param  list<string>  $inTrigrams  The model's columns that have a trigram index.
     */
    public static function order(Resource $resource, Builder $query, array $columns, string $search, array $inTrigrams = []): void
    {
        [$isWhole, $whole] = self::any($resource, $query, $columns, $search, $inTrigrams, isWhole: true);
        [$isStart, $start] = self::any($resource, $query, $columns, $search, $inTrigrams, isWhole: false);

        $query->orderBy(new Sql("case when {$isWhole} then 0 when {$isStart} then 1 else 2 end"))->getQuery()->addBinding([...$whole, ...$start], 'order');
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<Model>  $query
     * @param  list<Column<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @param  list<string>  $inTrigrams
     * @return array{string, list<mixed>}
     */
    private static function any(Resource $resource, Builder $query, array $columns, string $search, array $inTrigrams, bool $isWhole): array
    {
        $conditions = [];
        $bindings = [];
        foreach ($columns as $column) {
            $rows = $column instanceof RelatedColumn ? ListRecords::rows($resource, $query, Trash::relation($query, $column->relation())) : $query;
            [$like, $pattern] = $column->isExact
                ? Dialect::likeExactly($rows, $column->name(), $search, startsWith: true, endsWith: $isWhole)
                : Dialect::like($rows, $column->name(), $search, startsWith: true, endsWith: $isWhole, byTrigrams: $rows === $query && in_array($column->name(), $inTrigrams, true));
            if ($rows !== $query) {
                $related = $rows->toBase()->reorder()->select(new Sql('1'))->whereRaw(new Sql($like), [$pattern]);
                [$like, $pattern] = ["exists ({$related->toSql()})", $related->getBindings()];
            }
            $conditions[] = $like;
            array_push($bindings, ...(array) $pattern);
        }

        return [implode(' or ', $conditions), $bindings];
    }
}
