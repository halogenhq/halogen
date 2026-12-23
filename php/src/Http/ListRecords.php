<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Resource;
use Halogen\Schema\ListLayout;
use Halogen\Table\Column;
use Halogen\Table\FieldsFilter;
use Halogen\Table\Group;
use Halogen\Table\Tab;
use Halogen\Table\ValueFilter;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation;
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
     * @param  Builder<Model>  $query  Those of its records to look in.
     * @return Builder<Model>
     */
    public static function matching(Resource $resource, Builder $query, ListTable $table, ListQuery $asked): Builder
    {
        $asked->tab?->apply($query);
        $searches = [[$asked->search ?? '', $table->searched]];
        foreach ($asked->searchColumns as $name => $search) {
            $searches[] = [$search, $table->searchedAlone($name)];
        }
        foreach ($searches as [$search, $columns]) {
            foreach ($table->declared->splitsSearch ? self::terms($search) : array_filter([$search], fn (string $term): bool => $term !== '') as $term) {
                $query->where(function (Builder $query) use ($resource, $columns, $term): void {
                    foreach ($columns as $column) {
                        self::orContains($resource, $query, $column, $term);
                    }
                });
            }
        }
        foreach ($table->filters as $filter) {
            if ($filter instanceof ValueFilter && isset($asked->filters[$filter->name])) {
                $filter->apply($query, $asked->filters[$filter->name]);
            } elseif ($filter instanceof FieldsFilter && isset($asked->fields[$filter->name])) {
                $filter->apply($query, $asked->fields[$filter->name], function (Builder $related) use ($resource): void {
                    app(TenantOwnership::class)->scopeRelated($resource, $related);
                });
            }
        }

        if ($asked->layout === ListLayout::Calendar && $asked->calendar !== null && $asked->date !== null) {
            $table->calendar?->keep($query, $asked->calendar, $asked->date);
        } elseif ($asked->layout === ListLayout::Board && $table->board !== null) {
            BoardLanes::keep($query, $table->board, app(BoardLanes::class)->of($table->board));
        }

        return $query;
    }

    /**
     * The query with what the columns show of other tables.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public static function loaded(Resource $resource, Builder $query, ListTable $table, ListQuery $asked): Builder
    {
        foreach ([...array_map(fn (Column $column) => $column->column, $table->columns), $table->group($asked->group?->name)?->column] as $source) {
            if ($source instanceof RelatedColumn) {
                $query->with([$source->relation() => fn (Relation $related) => self::scoped($resource, $related)]);
            } elseif ($source instanceof Aggregate) {
                $source->select($query, function (Builder $related) use ($resource): void {
                    app(TenantOwnership::class)->scopeRelated($resource, $related);
                });
            }
        }

        return $query;
    }

    /**
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public static function sorted(Resource $resource, Builder $query, ListTable $table, ListQuery $asked): Builder
    {
        $group = $table->group($asked->group?->name);
        if ($group !== null) {
            self::orderByGroup($resource, $query, $group, $asked->group?->descending ? SortDirection::Descending : SortDirection::Ascending);
        }
        foreach ($asked->sort as $level) {
            foreach ($table->sortOf($level->name) as $column) {
                self::orderBy($resource, $query, $column, $level->descending ? SortDirection::Descending : SortDirection::Ascending);
            }
        }

        // Without a last level that no two records share, an engine may show a record on two pages and another on none.
        return $query->orderBy($query->getModel()->getQualifiedKeyName(), self::lastDirection($asked));
    }

    /**
     * The order of a list that pages by cursor, whose next page starts after the values of the last row. Each level is
     * selected under a name of its own, so that Laravel reads the value that the database compares and not what a cast or
     * an accessor makes of it.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public static function sortedForCursor(Resource $resource, Builder $query, ListTable $table, ListQuery $asked): Builder
    {
        $group = $table->group($asked->group?->name)?->column;
        $levels = $group === null ? [] : [[$group, $asked->group?->descending ? 'desc' : 'asc']];
        foreach ($asked->sort as $level) {
            foreach ($table->sortOf($level->name) as $column) {
                $levels[] = [$column, $level->descending ? 'desc' : 'asc'];
            }
        }
        if ($query->getQuery()->columns === null) {
            $query->select($query->qualifyColumn('*'));
        }
        foreach ($levels as $at => [$column, $direction]) {
            // The panel refuses to boot with an order of the host's own here.
            assert(! $column instanceof Closure);
            $name = $query->qualifyColumn($column->name());
            if ($column instanceof RelatedColumn) {
                $relation = $query->getRelation($column->relation());
                assert($relation instanceof BelongsTo);
                $related = self::scoped($resource, $relation->getRelated()->newQuery()->mergeConstraintsFrom($relation->getQuery()));
                $query->leftJoinSub(
                    $related->select(["{$relation->getQualifiedOwnerKeyName()} as halogen_key", "{$related->qualifyColumn($column->name())} as halogen_value"]),
                    "halogen_related_{$at}",
                    "halogen_related_{$at}.halogen_key",
                    '=',
                    $query->qualifyColumn($relation->getForeignKeyName()),
                );
                $name = "halogen_related_{$at}.halogen_value";
            }
            $query->addSelect("{$name} as halogen_sort_{$at}")->orderBy("halogen_sort_{$at}", $direction);
        }

        return $query->addSelect("{$query->getModel()->getQualifiedKeyName()} as halogen_sort_key")->orderBy('halogen_sort_key', self::lastDirection($asked));
    }

    /**
     * How many records each tab that counts them keeps, whatever the list's search and filters, in one query.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, int>
     */
    public static function counted(Resource $resource, ListTable $table): array
    {
        $tabs = array_values(array_filter($table->tabs, fn (Tab $tab): bool => $tab->countsRecords));
        if ($tabs === []) {
            return [];
        }
        $kept = array_map(function (Tab $tab) use ($resource): Builder {
            $query = $resource->scopedQuery();
            $tab->apply($query);

            return $query;
        }, $tabs);

        return array_combine(array_map(fn (Tab $tab): string => $tab->name, $tabs), self::counts($kept));
    }

    /**
     * How many records each of the queries keeps, in one query.
     *
     * @param  non-empty-list<Builder<Model>>  $queries
     * @return list<int>
     */
    public static function counts(array $queries): array
    {
        $connection = $queries[0]->getModel()->getConnection();
        $counts = $connection->query();
        foreach ($queries as $at => $query) {
            if ($query->getQuery()->columns === null) {
                $query->select($query->getModel()->getQualifiedKeyName());
            }
            $counts->selectSub($connection->query()->fromSub($query->toBase(), 'kept')->selectRaw('count(*)'), "count_{$at}");
        }
        $row = (array) $counts->first();

        return array_map(fn (int $at): int => (int) (is_numeric($row["count_{$at}"] ?? null) ? $row["count_{$at}"] : 0), array_keys($queries));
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

    /** @return 'asc'|'desc' */
    private static function lastDirection(ListQuery $asked): string
    {
        return (array_last($asked->sort) ?? $asked->group)?->descending ? 'desc' : 'asc';
    }

    /**
     * @template TQuery of Builder<Model>|Relation<*, *, *>
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  TQuery  $related
     * @return TQuery
     */
    private static function scoped(Resource $resource, Builder|Relation $related): Builder|Relation
    {
        if (! $related instanceof MorphTo) {
            app(TenantOwnership::class)->scopeRelated($resource, $related instanceof Relation ? $related->getQuery() : $related);
        }

        return $related;
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<Model>  $query
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     */
    private static function orContains(Resource $resource, Builder $query, ModelColumn|RelatedColumn $column, string $term): void
    {
        if ($column instanceof RelatedColumn) {
            $query->orWhereHas($column->relation(), fn (Builder $related) => Dialect::whereContains(self::scoped($resource, $related), $column->name(), $term));
        } else {
            Dialect::whereContains($query, $column->name(), $term, 'or');
        }
    }

    /**
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Closure(Builder<TModel>, SortDirection): mixed  $column
     */
    private static function orderBy(Resource $resource, Builder $query, ModelColumn|RelatedColumn|Aggregate|Closure $column, SortDirection $direction): void
    {
        if ($column instanceof Closure) {
            $column($query, $direction);

            return;
        }
        if ($column instanceof Aggregate) {
            $query->orderBy($column->name(), $direction);

            return;
        }
        if ($column instanceof ModelColumn) {
            Dialect::orderBy($query, $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column->name())), $direction);

            return;
        }
        self::orderByRelated($resource, $query, $column->relation(), $column->name(), $direction);
    }

    /**
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     */
    private static function orderByRelated(Resource $resource, Builder $query, string $relation, string $column, SortDirection $direction): void
    {
        $relation = $query->getRelation($relation);
        $related = self::scoped($resource, $relation->getRelationExistenceQuery($relation->getRelated()->newQuery(), $query)
            ->mergeConstraintsFrom($relation->getQuery()));
        $value = $related->select($related->qualifyColumn($column))->toBase()->reorder()->limit(1);

        Dialect::orderBy($query, "({$value->toSql()})", $direction, $value->getBindings());
    }

    /**
     * The records of one group follow each other: two related records with one title, or two texts that differ in their case
     * alone, are two groups.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     */
    private static function orderByGroup(Resource $resource, Builder $query, Group $group, SortDirection $direction): void
    {
        if ($group->column instanceof RelatedColumn) {
            self::orderBy($resource, $query, $group->column, $direction);
            self::orderByRelated($resource, $query, $group->column->relation(), $group->column->belongsTo()->getOwnerKeyName(), $direction);

            return;
        }
        $name = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($group->column->name()));
        if ($group->values() !== null) {
            Dialect::orderByPlace($query, $name, $group->values(), $direction);
        }
        Dialect::orderBy($query, $name, $direction);
        if (! $group->isOfDays()) {
            Dialect::orderExactly($query, $name, $direction);
        }
    }
}
