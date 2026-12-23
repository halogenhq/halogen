<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Halogen\Http\ListQuery;
use Halogen\Http\ListTable;
use Halogen\Schema\SortLevel;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\Pagination;
use Halogen\Table\SourceQuery;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Pagination\Paginator;
use Illuminate\Support\Collection;
use SortDirection;

/**
 * The pages of a list whose records a store reads.
 *
 * @internal
 */
final readonly class StorePages
{
    // Past this an offset is no whole number.
    private const int MAX_PAGE = 1_000_000_000;

    /** @param RecordStore<Model> $store */
    public function __construct(private RecordStore $store) {}

    /**
     * @param  int|null  $perPage  In place of one of the table's page sizes.
     * @return LengthAwarePaginator<int, Model>|Paginator<int, Model>
     */
    public function read(ListTable $table, ListQuery $asked, string $pageName, ?int $perPage = null): LengthAwarePaginator|Paginator
    {
        $isPaged = $table->declared->pagination !== Pagination::None;
        $query = new SourceQuery(
            $asked->search,
            array_map(fn ($column): string => $column->name(), $table->searched),
            $this->sorted($asked->sort, $isPaged),
            [...$asked->filters, ...$asked->fields],
            $isPaged ? min($asked->page ?? 1, self::MAX_PAGE) : 1,
            $perPage ?? $table->declared->perPage($asked->perPage),
        );
        [$rows, $total] = $this->rows($query);
        $options = ['path' => request()->url(), 'pageName' => $pageName];

        return $total === null
            ? new Paginator($rows, $query->perPage, $query->page, $options)
            : new LengthAwarePaginator($rows->take($query->perPage), max(0, $total), $query->perPage, $query->page, $options);
    }

    /**
     * The keys of all that the list matches but some, and one more than the limit where there are too many.
     *
     * @param  list<string>  $except
     * @return list<string>
     */
    public function keys(ListTable $table, ListQuery $asked, array $except, int $most): array
    {
        $isPaged = $table->declared->pagination !== Pagination::None;
        $perPage = max([$table->declared->perPage(null), ...$table->declared->pageSizes()]);
        $keys = [];
        $left = array_flip($except);
        for ($page = 1; ; $page++) {
            [$rows, $total] = $this->rows(new SourceQuery($asked->search, array_map(fn ($column): string => $column->name(), $table->searched), $this->sorted([], $isPaged), [...$asked->filters, ...$asked->fields], $page, $perPage));
            foreach ($rows->take($perPage) as $record) {
                $key = (string) RecordKey::of($record->getRouteKey());
                if (! isset($left[$key])) {
                    $keys[$key] = true;
                }
            }
            $isLast = $total === null ? $rows->count() <= $perPage : $page * $perPage >= $total;
            if ($isLast || $rows->isEmpty() || ! $isPaged || count($keys) > $most) {
                return array_map(strval(...), array_slice(array_keys($keys), 0, $most + 1));
            }
        }
    }

    /** @return Collection<int, Model> */
    public function first(int $count): Collection
    {
        return $this->rows(new SourceQuery(null, [], $this->sorted([], isPaged: $this->store->sorts() !== []), [], 1, $count))[0]->take($count);
    }

    /** @return list<string> What the table asks that the store can't answer. */
    public function problems(Table $table): array
    {
        $sorts = $this->store->sorts();
        $key = $this->key();
        $asked = [
            ...array_map(fn (Column $column): string => $column->name(), array_filter($table->columns, fn (Column $column): bool => $column->isSortable)),
            ...array_map(fn ($level): string => $level->name, $table->defaultSort),
        ];
        $unsorted = array_unique(array_diff($asked, $sorts));
        $unfiltered = array_diff(array_map(fn (Filter $filter): string => $filter->name, $table->filters), $this->store->filterable());
        $isSearched = $table->searchable !== [] || array_any($table->columns, fn (Column $column): bool => $column->isSearchable);

        return array_keys(array_filter([
            'sortable() lacks ['.implode(', ', $unsorted).'], which the table sorts by.' => $unsorted !== [],
            "sortable() lacks the key [{$key}], which ends every order of a table with pages." => ! in_array($key, $sorts, true) && ($sorts !== [] || $table->pagination !== Pagination::None),
            'the table searches, and isSearchable() says that the source doesn\'t.' => $isSearched && ! $this->store->isSearchable(),
            'filterable() lacks ['.implode(', ', $unfiltered).'], which the table filters by.' => $unfiltered !== [],
        ]));
    }

    /** @return array{Collection<int, Model>, int|null} */
    private function rows(SourceQuery $query): array
    {
        $page = $this->store->records($query);

        return [new Collection(array_map(fn (Model $record): Model => StoredRecord::of($record), iterator_to_array($page->rows, false))), $page->total];
    }

    /**
     * @param  list<SortLevel>  $levels
     * @return array<string, SortDirection>
     */
    private function sorted(array $levels, bool $isPaged): array
    {
        $sort = [];
        foreach ($levels as $level) {
            $sort[$level->name] ??= $level->descending ? SortDirection::Descending : SortDirection::Ascending;
        }

        return $sort === [] && ! $isPaged ? [] : $sort + [$this->key() => SortDirection::Ascending];
    }

    private function key(): string
    {
        return new ($this->store->model())()->getKeyName();
    }
}
