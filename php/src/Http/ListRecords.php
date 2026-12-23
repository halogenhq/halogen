<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Trash;
use Halogen\Resource;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\Filter;
use Halogen\Table\Tab;
use Halogen\Table\TrashedFilter;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\Database\Eloquent\SoftDeletingScope;
use Illuminate\Database\Query\Builder as Query;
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
        $search = $asked->search ?? '';
        self::searching($resource, $query, $table->searched, $table->declared->splitsSearch ? self::terms($search) : array_filter([$search]));
        foreach ($table->filters as $filter) {
            if (isset($asked->filters[$filter->name])) {
                $filter->apply($query, $asked->filters[$filter->name]);
            }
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
    public static function loaded(Resource $resource, Builder $query, ListTable $table): Builder
    {
        return self::load($resource, $query, array_map(fn (Column $column) => $column->column, $table->columns));
    }

    /**
     * The query with what the sources read of other tables.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @param  iterable<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed>  $sources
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
                $source->select($query, fn (Builder $related) => self::scoped($resource, $related));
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
        $levels = [];
        foreach ($asked->sort as $level) {
            foreach ($table->sortOf($level->name) as $column) {
                $levels[] = [$column, $level->descending ? 'desc' : 'asc'];
            }
        }
        if ($query->getQuery()->columns === null) {
            $query->select($query->qualifyColumn('*'));
        }
        foreach ($levels as $at => [$column, $direction]) {
            $name = $query->qualifyColumn($column->name());
            if ($column instanceof RelatedColumn) {
                $relation = $query->getRelation($column->relation());
                assert($relation instanceof BelongsTo);
                Trash::withParent($relation);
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
        $connection = $resource->scopedQuery()->getModel()->getConnection();
        $counts = $connection->query();
        foreach ($tabs as $at => $tab) {
            $query = $resource->scopedQuery();
            $tab->apply($query);
            if ($query->getQuery()->columns === null) {
                $query->select($query->getModel()->getQualifiedKeyName());
            }
            $counts->selectSub($connection->query()->fromSub($query->toBase(), 'kept')->selectRaw('count(*)'), "tab_{$at}");
        }
        $row = (array) $counts->first();

        return array_combine(
            array_map(fn (Tab $tab): string => $tab->name, $tabs),
            array_map(fn (int $at): int => (int) (is_numeric($row["tab_{$at}"] ?? null) ? $row["tab_{$at}"] : 0), array_keys($tabs)),
        );
    }

    /**
     * Keeps the records that hold each term in one of the columns.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<Model>  $query
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @param  array<string>  $terms
     * @return Builder<Model>
     */
    public static function searching(Resource $resource, Builder $query, array $columns, array $terms): Builder
    {
        foreach ($terms as $term) {
            $query->where(function (Builder $query) use ($resource, $columns, $term): void {
                foreach ($columns as $column) {
                    self::orContains($resource, $query, $column, $term);
                }
            });
        }

        return $query;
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
    public static function lastDirection(ListQuery $asked): string
    {
        return (array_last($asked->sort)->descending ?? false) ? 'desc' : 'asc';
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
            // The relation's query takes the trash where the column shows it, which `orWhereHas()` leaves out.
            $query->orWhereHas($column->relation(), fn (Builder $related) => Dialect::whereContains(self::scoped($resource, $column->isOfParent() ? $related->withoutGlobalScope(SoftDeletingScope::class) : $related), $column->name(), $term));
        } else {
            Dialect::whereContains($query, $column->name(), $term, 'or');
        }
    }

    /**
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate  $column
     */
    private static function orderBy(Resource $resource, Builder $query, ModelColumn|RelatedColumn|Aggregate $column, SortDirection $direction): void
    {
        if ($column instanceof Aggregate) {
            $query->orderBy($column->name(), $direction);

            return;
        }
        if ($column instanceof ModelColumn) {
            Dialect::orderBy($query, $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column->name())), $direction);

            return;
        }
        $value = self::related($resource, $query, $column);

        Dialect::orderBy($query, "({$value->toSql()})", $direction, $value->getBindings());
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
            $column instanceof Aggregate => $column->select($query, fn (Builder $related) => self::scoped($resource, $related)),
            $column instanceof RelatedColumn => $query->selectSub(self::related($resource, $query, $column), $name),
            default => $query->addSelect("{$query->qualifyColumn($column->name())} as {$name}"),
        };
    }

    /**
     * The value of the related record, which a row of the query asks for.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @param  RelatedColumn<*, mixed>  $column
     */
    private static function related(Resource $resource, Builder $query, RelatedColumn $column): Query
    {
        $relation = $query->getRelation($column->relation());
        Trash::withParent($relation);
        $related = self::scoped($resource, $relation->getRelationExistenceQuery($relation->getRelated()->newQuery(), $query)
            ->mergeConstraintsFrom($relation->getQuery()));

        return $related->select($related->qualifyColumn($column->name()))->toBase()->reorder()->limit(1);
    }
}
