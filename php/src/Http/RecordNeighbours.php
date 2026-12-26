<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Sql;
use Halogen\Resource;
use Halogen\Schema\RecordNavigation;
use Halogen\Support\RecordKey;
use Halogen\Table\Lens;
use Halogen\Table\Nulls;
use Halogen\Table\Ordering;
use Halogen\Table\Pagination;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder as Query;
use Illuminate\Http\Request;
use Illuminate\Support\Collection;
use Stringable;

/**
 * The records beside a page's own in the list that the page was opened from. The query is the browser's, so it passes
 * through what the list reads its own address with.
 *
 * @internal
 */
final readonly class RecordNeighbours
{
    // A page counts no further for the record's place, where the table's `countLimit()` isn't lower.
    private const int MAX_COUNTED = 10_000;

    // The most keys that a page reads of a list that no columns order, to find its record among them.
    private const int MAX_LISTED = 1_000;

    // How many records on a side each read asks the policy about, which mostly allows the first.
    private const array READS = [1, 9, 90];

    public function __construct(private ListTables $tables, private ResourceAccess $access) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  string  $list  The query string of the list.
     * @param  string  $ability  Of a record whose page the user may open.
     * @return RecordNavigation|null Null for a list that the user can't open, or that isn't one.
     */
    public function of(Resource $resource, Model $record, string $list, string $ability): ?RecordNavigation
    {
        if (substr_count($list, '&') >= (int) ini_get('max_input_vars')) {
            return null;
        }
        parse_str($list, $asked);
        if (isset($asked['lens'])) {
            $lens = array_find($resource->resolveLenses(), fn (Lens $lens): bool => $lens->name === $asked['lens']);
            if ($lens === null) {
                return null;
            }
            $resource = $resource->through($lens);
        }
        if (! $this->access->allows($resource, 'viewAny')) {
            return null;
        }
        $table = $this->tables->of($resource);
        $read = ListQuery::read(new Request(array_diff_key($asked, ['cursor' => true])), $table);
        $matching = ListRecords::matching($resource, ListRecords::listed($resource, $table, $read), $table, $read);

        $levels = self::levels($table, $read);

        return $levels !== null && ($matching->getQuery()->orders ?? []) === []
            ? $this->around($resource, $record, $table, $read, $matching, $ability, $levels)
            : $this->among($resource, $record, $table, $read, $matching, $ability);
    }

    /**
     * Compares each record with the page's own by the order of the list, so that one which left the list keeps its place.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Builder<Model>  $matching
     * @param  list<array{ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate, bool, Ordering}>  $levels
     */
    private function around(Resource $resource, Model $record, ListTable $table, ListQuery $asked, Builder $matching, string $ability, array $levels): RecordNavigation
    {
        $columns = array_column($levels, 0);
        $listed = self::keyed($resource, $matching, $columns);
        $own = self::keyed($resource, $record->newQueryWithoutScopes()->whereKey($record->getKey()), $columns);
        $order = array_map(fn (array $level, int $at): array => [self::name($level[0], $at), $level[1], $level[2]], $levels, array_keys($levels));
        $order[] = ['halogen_key', ListRecords::lastDirection($asked->sort, $asked) === 'desc', new Ordering];
        $isText = $table->declared->pagination !== Pagination::Cursor;
        $beside = fn (bool $isNext): Query => $this->beside($matching, $listed, $own, $order, $isNext, $isText);

        $most = self::most($table);
        $total = self::count($matching, (clone $listed), $most);
        $isListed = $matching->getQuery()->newQuery()->fromSub($listed, 'halogen_list')->where('halogen_key', $record->getKey())->exists();
        $position = $isListed ? self::count($matching, $beside(false)->reorder(), $most) : null;

        return new RecordNavigation(
            next: $this->nearest($resource, $beside(true), $ability),
            position: $position === null || $position + 1 > $most ? null : $position + 1,
            previous: $this->nearest($resource, $beside(false), $ability),
            total: $total > $most ? null : $total,
        );
    }

    /**
     * The columns that order the list, each with whether it goes down. Null for a list in groups of another value than
     * a day, by relevance or in an order of the host's own, which no column holds.
     *
     * @return list<array{ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate, bool, Ordering}>|null
     */
    private static function levels(ListTable $table, ListQuery $asked): ?array
    {
        $group = $table->group($asked->group?->name);
        // Days follow each other as their moments do. Other groups order by more than a column's value.
        if ($asked->isByRelevance || $group !== null && (! $group->isOfDays() || $group->column instanceof RelatedColumn)) {
            return null;
        }
        $levels = $group === null ? [] : [[$group->column, $asked->group->descending ?? false, $table->orderingOf($group->name())]];
        foreach ($asked->sort as $level) {
            foreach ($table->sortOf($level->name, $asked->locale) as $column) {
                if ($column instanceof Closure) {
                    return null;
                }
                $levels[] = [$column, $level->descending, $table->orderingOf($level->name)];
            }
        }

        return $levels;
    }

    /**
     * The keys of the records with what the list orders them by.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Builder<Model>  $query
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate>  $columns
     */
    private static function keyed(Resource $resource, Builder $query, array $columns): Query
    {
        $query = $query->clone()->select("{$query->getModel()->getQualifiedKeyName()} as halogen_key");
        foreach ($columns as $at => $column) {
            ListRecords::select($resource, $query, $column, self::name($column, $at));
        }

        return $query->toBase();
    }

    /** @param ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate $column */
    private static function name(ModelColumn|RelatedColumn|Aggregate $column, int $at): string
    {
        // Laravel names a count itself.
        return $column instanceof Aggregate ? $column->name() : "halogen_sort_{$at}";
    }

    /**
     * Those after the page's own, or before it, from the nearest.
     *
     * @param  Builder<Model>  $of
     * @param  list<array{string, bool, Ordering}>  $order  The name of each level, and whether it goes down.
     */
    private function beside(Builder $of, Query $listed, Query $own, array $order, bool $isNext, bool $isText): Query
    {
        $wrap = fn (string $name): string => $listed->getGrammar()->wrap($name);
        $compared = fn (string $name, Ordering $ordering): string => $isText ? Dialect::collated($of, $wrap($name), $ordering->collation) : $wrap($name);
        $query = $listed->newQuery()->select('halogen_list.halogen_key')->fromSub($listed, 'halogen_list')->crossJoinSub($own, 'halogen_own');
        $query->where(function (Query $query) use ($order, $isNext, $wrap, $compared): void {
            foreach ($order as $at => [$name, $isDescending, $ordering]) {
                $query->orWhere(function (Query $query) use ($order, $at, $name, $isDescending, $ordering, $isNext, $wrap, $compared): void {
                    foreach (array_slice($order, 0, $at) as [$equal, , $equalBy]) {
                        [$one, $own] = ["halogen_list.{$equal}", "halogen_own.{$equal}"];
                        $query->whereRaw(new Sql("({$compared($one, $equalBy)} = {$wrap($own)} or ({$wrap($one)} is null and {$wrap($own)} is null))"));
                    }
                    [$one, $own] = ["halogen_list.{$name}", "halogen_own.{$name}"];
                    $operator = $isNext === $isDescending ? '<' : '>';
                    // The records without a value are on one end, whichever way the list goes.
                    [$here, $there] = $isNext === ($ordering->nulls === Nulls::Last) ? ['is null', 'is not null'] : ['is not null', 'is null'];
                    $query->whereRaw(new Sql("({$compared($one, $ordering)} {$operator} {$wrap($own)} or ({$wrap($one)} {$here} and {$wrap($own)} {$there}))"));
                });
            }
        });
        foreach ($order as [$name, $isDescending, $ordering]) {
            $query->orderBy(new Sql("{$wrap("halogen_list.{$name}")} is null"), $isNext === ($ordering->nulls === Nulls::Last) ? 'asc' : 'desc');
            $query->orderBy(new Sql($compared("halogen_list.{$name}", $ordering)), $isNext === $isDescending ? 'desc' : 'asc');
        }

        return $query;
    }

    /** The most records that a list counts, where its own pages count all or none. */
    public static function most(ListTable $table): int
    {
        return min($table->declared->countLimit ?? self::MAX_COUNTED, self::MAX_COUNTED);
    }

    /** @param Builder<Model> $of */
    private static function count(Builder $of, Query $query, int $most): int
    {
        return $of->getQuery()->newQuery()->fromSub($query->select(new Sql('1 as halogen_one'))->limit($most + 1), 'halogen_counted')->count();
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function nearest(Resource $resource, Query $beside, string $ability): ?string
    {
        $offset = 0;
        foreach (self::READS as $limit) {
            $keys = (clone $beside)->offset($offset)->limit($limit)->pluck('halogen_key');
            $found = $this->first($resource, $keys, $ability);
            if ($found !== null || $keys->count() < $limit) {
                return $found;
            }
            $offset += $limit;
        }

        return null;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Collection<int, mixed>  $keys
     */
    private function first(Resource $resource, Collection $keys, string $ability): ?string
    {
        $records = $keys->isEmpty() ? new Collection : $resource->reachedQuery()->whereKey($keys->all())->get()->keyBy(fn (Model $record): string => self::text($record->getKey()));
        $found = $keys->map(fn (mixed $key): ?Model => $records->get(self::text($key)))
            ->first(fn (?Model $record): bool => $record !== null && $this->access->allows($resource, $ability, $record));

        return $found === null ? null : (string) RecordKey::of($found->getRouteKey());
    }

    /**
     * Finds the record among the keys of the list, whose order nothing here can compare by.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Builder<Model>  $matching
     */
    private function among(Resource $resource, Model $record, ListTable $table, ListQuery $asked, Builder $matching, string $ability): RecordNavigation
    {
        $name = $matching->getModel()->getKeyName();
        $keys = ListRecords::sorted($resource, ListRecords::loaded($resource, $matching, $table, $asked), $table, $asked)->limit(self::MAX_LISTED + 1)->toBase()->get()->pluck($name)->values();
        $counted = min(self::most($table), self::MAX_LISTED);
        $total = $keys->count() > $counted ? null : $keys->count();
        $keys = $keys->take(self::MAX_LISTED);
        $at = $keys->search(fn (mixed $key): bool => self::text($key) === self::text($record->getKey()));
        if ($at === false) {
            return new RecordNavigation(null, null, null, $total);
        }
        $most = array_sum(self::READS);

        return new RecordNavigation(
            next: $this->first($resource, $keys->slice($at + 1, $most)->values(), $ability),
            position: $at + 1 > $counted ? null : $at + 1,
            previous: $this->first($resource, $keys->take($at)->reverse()->take($most)->values(), $ability),
            total: $total,
        );
    }

    /** Compares a key of the database with that of a model, which casts it. */
    private static function text(mixed $key): string
    {
        return is_scalar($key) || $key instanceof Stringable ? (string) $key : '';
    }
}
