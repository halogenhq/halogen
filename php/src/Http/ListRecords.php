<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Resource;
use Halogen\Table\Column;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/**
 * The records that a list's query matches.
 *
 * @internal
 */
final class ListRecords
{
    // Past these, the search is one phrase.
    private const int MAX_TERMS = 50;

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return Builder<Model>
     */
    public static function matching(Resource $resource, ListTable $table, ListQuery $asked): Builder
    {
        $query = $resource->scopedQuery();
        foreach (self::terms($asked->search ?? '') as $term) {
            $query->where(function (Builder $query) use ($table, $term): void {
                foreach ($table->searched() as $column) {
                    self::orContains($query, $column, $term);
                }
            });
        }
        foreach ($table->filters as $filter) {
            if (isset($asked->filters[$filter->name])) {
                $filter->apply($query, $asked->filters[$filter->name]);
            }
        }

        return $query;
    }

    /**
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public static function sorted(Builder $query, ListTable $table, ListQuery $asked): Builder
    {
        $key = $query->getModel()->getKeyName();
        $isDescending = false;
        foreach ($asked->sort as $level) {
            $isDescending = $level->descending;
            $column = $table->sortOf($level->name);
            if ($column !== null) {
                self::orderBy($query, $column, $isDescending ? SortDirection::Descending : SortDirection::Ascending);
            }
        }

        // Without a last level that no two records share, an engine may show a record on two pages and another on none.
        return $query->orderBy($query->qualifyColumn($key), $isDescending ? 'desc' : 'asc');
    }

    /**
     * The words of a search, where a quoted phrase is one.
     *
     * @return list<string>
     */
    public static function terms(string $search): array
    {
        preg_match_all('/(?:"[^"]*(?:"|$)|[^\s"]+)+/u', $search, $found);
        $terms = array_values(array_filter(array_map(fn (string $term): string => trim(str_replace('"', '', $term)), $found[0]), fn (string $term): bool => $term !== ''));

        return count($terms) > self::MAX_TERMS ? [$search] : $terms;
    }

    /** @param Builder<Model> $query */
    private static function orContains(Builder $query, Column $column, string $term): void
    {
        $name = $column->column->name();
        if ($column->column instanceof RelatedColumn) {
            $query->orWhereHas($column->column->relation(), fn (Builder $related) => Dialect::whereContains($related, $name, $term));
        } else {
            Dialect::whereContains($query, $name, $term, 'or');
        }
    }

    /**
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     */
    private static function orderBy(Builder $query, ModelColumn|RelatedColumn $column, SortDirection $direction): void
    {
        if ($column instanceof ModelColumn) {
            Dialect::orderBy($query, $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column->name())), $direction);

            return;
        }
        $relation = $query->getRelation($column->relation());
        $related = $relation->getRelationExistenceQuery($relation->getRelated()->newQuery(), $query)
            ->mergeConstraintsFrom($relation->getQuery());
        $value = $related->select($related->qualifyColumn($column->name()))->toBase()->reorder()->limit(1);

        Dialect::orderBy($query, "({$value->toSql()})", $direction, $value->getBindings());
    }
}
