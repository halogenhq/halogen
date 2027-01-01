<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Sql;
use Halogen\Eloquent\Trash;
use Halogen\Resource;
use Halogen\Schema\ListLayout;
use Halogen\Schema\SortLevel;
use Halogen\Stores\StorePages;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\FieldsFilter;
use Halogen\Table\Filter;
use Halogen\Table\Group;
use Halogen\Table\Ordering;
use Halogen\Table\Tab;
use Halogen\Table\TrashedFilter;
use Halogen\Table\ValueFilter;
use Halogen\Tenancy\TenantOwnership;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\Database\Query\Builder as Query;
use SortDirection;

/**
 * The records that a list's query matches.
 *
 * @internal
 */
final class ListRecords
{
    /**
     * What the list looks in: those of the trash too once its filter asks for them.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return Builder<Model>
     */
    public static function listed(Resource $resource, ListTable $table, ListQuery $asked): Builder
    {
        $isInTrash = array_any($table->filters, fn (Filter $filter): bool => $filter instanceof TrashedFilter && isset($asked->filters[$filter->name]));

        return $isInTrash ? $resource->reachedQuery() : $resource->scopedQuery();
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Builder<Model>  $query  Those of its records to look in.
     * @return Builder<Model>
     */
    public static function matching(Resource $resource, Builder $query, ListTable $table, ListQuery $asked): Builder
    {
        $asked->tab?->apply($query);
        ListSearch::keep($resource, $query, $table, $asked);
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
            BoardLanes::keep($query, $table->board->column, app(BoardLanes::class)->of($table->board));
        } elseif ($asked->layout === ListLayout::Planner && $asked->planner !== null && $asked->date !== null && ($row = $table->planner?->row()) !== null) {
            BoardLanes::keep($query, $row, app(BoardLanes::class)->of($table->planner));
            $table->planner->keep($query, $asked->planner, $asked->date);
        }

        return $query;
    }

    /**
     * The route keys of all that the list matches but some, and one more than the limit where there are too many.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $except
     * @return list<string>
     */
    public static function keys(Resource $resource, ListTable $table, ListQuery $asked, array $except, int $most): array
    {
        $store = $resource->recordStore();
        if ($store !== null) {
            return (new StorePages($store))->keys($table, $asked, $except, $most);
        }
        $query = self::matching($resource, self::listed($resource, $table, $asked), $table, $asked);
        $key = $query->getModel()->getRouteKeyName();
        $selected = $query->whereNotIn($query->qualifyColumn($key), array_filter($except, fn (string $one): bool => Conditions::takesKey($query->getModel(), $key, $one)))
            ->orderBy($query->getModel()->getQualifiedKeyName())
            ->limit($most + 1)
            // One model at a time, as a queued run takes many.
            ->cursor();

        return array_values(iterator_to_array($selected->map(fn (Model $record): string => (string) RecordKey::of($record->getRouteKey()))));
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
        $sources = array_map(fn (Column $column) => $column->column, $table->columns);

        return self::load($resource, $query, array_filter([...$sources, $table->group($asked->group?->name)?->column]));
    }

    /**
     * The query with what the sources read of other tables.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @param  iterable<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed|RelatedTrend>  $sources
     * @return Builder<TModel>
     */
    public static function load(Resource $resource, Builder $query, iterable $sources): Builder
    {
        foreach ($sources as $source) {
            if ($source instanceof RelatedColumn) {
                $query->with([$source->relation() => function (Relation $related) use ($resource): void {
                    Trash::withParent($related);
                    self::scoped($resource, $related);
                }]);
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
            self::orderByGroup($resource, $query, $group, $asked->group?->descending ? SortDirection::Descending : SortDirection::Ascending, $table->orderingOf($group->name()));
        }
        // The records that are as relevant, such as those found by a related column, follow the list's own order.
        $levels = self::levels($table, $asked);
        if ($asked->isByRelevance) {
            [$words] = Dialect::fullTextWords($query, ListSearch::terms($asked->search ?? ''));
            Dialect::orderByRelevance($query, ListSearch::indexed($table->searched), $words, $table->declared->searchLanguage, $table->declared->searchVector?->name());
        }
        foreach ($levels as $level) {
            foreach ($table->sortOf($level->name, $asked->locale) as $column) {
                self::orderBy($resource, $query, $column, $level->descending ? SortDirection::Descending : SortDirection::Ascending, $table->orderingOf($level->name));
            }
        }

        // Without a last level that no two records share, an engine may show a record on two pages and another on none.
        return $query->orderBy($query->getModel()->getQualifiedKeyName(), self::lastDirection($levels, $asked));
    }

    /**
     * The keys alone in the order of `sorted()`. Null for a query or an order of the host's own, which may read what else is
     * selected.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<Model>  $query
     * @return Builder<Model>|null
     */
    public static function sortedKeys(Resource $resource, Builder $query, ListTable $table, ListQuery $asked): ?Builder
    {
        // With what the model's global scopes add.
        $base = $query->toBase();
        $columns = array_merge([], ...array_map(fn (SortLevel $level): array => $table->sortOf($level->name, $asked->locale), self::levels($table, $asked)));
        $isPlain = $base->distinct === false && array_filter([$base->columns, $base->joins, $base->groups, $base->havings, $base->unions, $base->orders]) === [];
        if (! $isPlain || array_any($columns, fn (mixed $column): bool => $column instanceof Closure)) {
            return null;
        }
        $query->select($query->getModel()->getQualifiedKeyName());

        return self::sorted($resource, $query, $table, $asked);
    }

    /** @return list<SortLevel> */
    private static function levels(ListTable $table, ListQuery $asked): array
    {
        return $asked->isByRelevance ? $table->defaultSort() : $asked->sort;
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
            foreach ($table->sortOf($level->name, $asked->locale) as $column) {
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
                $relation = Trash::relation($query, $column->relation());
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

        return $query->addSelect("{$query->getModel()->getQualifiedKeyName()} as halogen_sort_key")->orderBy('halogen_sort_key', self::lastDirection($asked->sort, $asked));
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
     * How many records each of the queries keeps, in one query, which counts no more than the limit.
     *
     * @param  non-empty-list<Builder<Model>>  $queries
     * @return list<int>
     */
    public static function counts(array $queries, ?int $limit = null): array
    {
        $connection = $queries[0]->getModel()->getConnection();
        $counts = $connection->query();
        foreach ($queries as $at => $query) {
            if ($query->getQuery()->columns === null) {
                $query->select($query->getModel()->getQualifiedKeyName());
            }
            if ($limit !== null) {
                $query->limit($limit);
            }
            $counts->selectSub($connection->query()->fromSub($query->toBase(), 'kept')->selectRaw('count(*)'), "count_{$at}");
        }
        $row = (array) $counts->first();

        return array_map(fn (int $at): int => (int) (is_numeric($row["count_{$at}"] ?? null) ? $row["count_{$at}"] : 0), array_keys($queries));
    }

    /**
     * @param  list<SortLevel>  $levels
     * @return 'asc'|'desc'
     */
    public static function lastDirection(array $levels, ListQuery $asked): string
    {
        return (array_last($levels) ?? $asked->group)?->descending ? 'desc' : 'asc';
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
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Closure(Builder<TModel>, SortDirection): mixed  $column
     */
    private static function orderBy(Resource $resource, Builder $query, ModelColumn|RelatedColumn|Aggregate|Closure $column, SortDirection $direction, Ordering $ordering): void
    {
        if ($column instanceof Closure) {
            $column($query, $direction);

            return;
        }
        if ($column instanceof Aggregate) {
            $value = self::total($resource, $query, $column);
            Dialect::orderByValue($query, "({$value->toSql()})", $direction, $value->getBindings(), $column->isText() ? $ordering : new Ordering($ordering->nulls), $column->isNullable());

            return;
        }
        if ($column instanceof ModelColumn) {
            Dialect::orderBy($query, $column->name(), $direction, $ordering);

            return;
        }
        self::orderByRelated($resource, $query, $column->relation(), $column->name(), $direction, $ordering);
    }

    /**
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     */
    private static function orderByRelated(Resource $resource, Builder $query, string $relation, string $column, SortDirection $direction, Ordering $ordering = new Ordering): void
    {
        $value = self::related($resource, $query, $relation, $column);

        Dialect::orderByValue($query, "({$value->toSql()})", $direction, $value->getBindings(), $ordering);
    }

    /**
     * What orders the list, under a name of its own.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<Model>  $query
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate  $column
     */
    public static function select(Resource $resource, Builder $query, ModelColumn|RelatedColumn|Aggregate $column, string $name): void
    {
        match (true) {
            $column instanceof Aggregate => $query->selectSub(self::total($resource, $query, $column), $name),
            $column instanceof RelatedColumn => $query->selectSub(self::related($resource, $query, $column->relation(), $column->name()), $name),
            // A comparison reads the text of a translated value as the order does.
            str_contains($column->name(), '->') => $query->addSelect(new Sql(Dialect::comparable($query, $column->name())." as {$name}")),
            default => $query->addSelect("{$query->qualifyColumn($column->name())} as {$name}"),
        };
    }

    /**
     * The records that a row of the query relates, those that its cell reads.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @param  Relation<Model, TModel, *>  $relation
     * @return Builder<Model>
     */
    public static function rows(Resource $resource, Builder $query, Relation $relation): Builder
    {
        return self::scoped($resource, $relation->getRelationExistenceQuery($relation->getRelated()->newQuery(), $query)
            ->mergeConstraintsFrom($relation->getQuery()));
    }

    /**
     * The value of the related record, which a row of the query asks for.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     */
    private static function related(Resource $resource, Builder $query, string $relation, string $column): Query
    {
        $relation = Trash::relation($query, $relation);
        $related = self::rows($resource, $query, $relation);

        return $related->select(new Sql(Dialect::comparable($related, $column)))->toBase()->reorder()->limit(1);
    }

    /**
     * What the database computes of the records that a row of the query relates.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     */
    private static function total(Resource $resource, Builder $query, Aggregate $total): Query
    {
        $related = self::rows($resource, $query, $query->getRelation($total->relation()));

        return $related->select($total->over($related))->toBase()->reorder();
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
    private static function orderByGroup(Resource $resource, Builder $query, Group $group, SortDirection $direction, Ordering $ordering): void
    {
        if ($group->column instanceof RelatedColumn) {
            self::orderBy($resource, $query, ListTable::inLanguage($group->column), $direction, $ordering);
            self::orderByRelated($resource, $query, $group->column->relation(), $group->column->belongsTo()->getOwnerKeyName(), $direction);

            return;
        }
        $name = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($group->column->name()));
        if ($group->values() !== null) {
            Dialect::orderByPlace($query, $name, $group->values(), $direction);
        }
        Dialect::orderBy($query, $group->column->name(), $direction, $ordering);
        if (! $group->isOfDays()) {
            Dialect::orderExactly($query, $name, $direction);
        }
    }
}
