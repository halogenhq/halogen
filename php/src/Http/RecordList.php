<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\Page;
use Halogen\Eloquent\Trash;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\BoardColumnRecords;
use Halogen\Schema\Color;
use Halogen\Schema\ColumnSummary;
use Halogen\Schema\CustomColor;
use Halogen\Schema\FilterForm;
use Halogen\Schema\FilterIndicator;
use Halogen\Schema\IconElement;
use Halogen\Schema\ListLayout;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\PlannerRow;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\RecordGroup;
use Halogen\Schema\ResourceRecord;
use Halogen\Schema\SearchMode;
use Halogen\Schema\TableQuery;
use Halogen\Schema\TableSummaries;
use Halogen\Stores\StorePages;
use Halogen\Support\RecordKey;
use Halogen\Table\Board;
use Halogen\Table\Column;
use Halogen\Table\EditableColumn;
use Halogen\Table\FieldsFilter;
use Halogen\Table\Filter;
use Halogen\Table\FormFilter;
use Halogen\Table\Group;
use Halogen\Table\IconColumn;
use Halogen\Table\Pagination;
use Halogen\Tenancy\TenantOwnership;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Pagination\Cursor;
use Illuminate\Pagination\CursorPaginator;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Pagination\Paginator;
use Illuminate\Support\Arr;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;
use Inertia\ScrollMetadata;
use LogicException;

/**
 * A page of a resource's list, read once for the props that share it.
 *
 * @internal
 */
final class RecordList
{
    // An offset past this is no page that a list has.
    private const int MAX_PAGE = 1_000_000_000;

    /** @var LengthAwarePaginator<int, Model>|Paginator<int, Model>|CursorPaginator<int, Model>|null */
    private LengthAwarePaginator|Paginator|CursorPaginator|null $page = null;

    /** @var list<ResourceRecord>|null */
    private ?array $rows = null;

    /** @var list<BoardColumnRecords>|null */
    private ?array $boardColumns = null;

    /** @var Map<Map<RecordActionState>>|null */
    private ?Map $actions = null;

    /** @var Map<list<string>>|null */
    private ?Map $bulk = null;

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Builder<Model>|null  $records  Fewer of the resource's records, already in the user's reach.
     * @param  string|null  $namespace  What the query string keeps the list's state under.
     * @param  string|null  $row  The route key of the one record that a list which scrolls reads again.
     * @param  int|null  $perPage  How many records a widget shows, in place of one of the table's page sizes.
     */
    public function __construct(
        private readonly Resource $resource,
        private readonly ListTable $table,
        private readonly ListQuery $asked,
        private readonly ResourceAccess $access,
        private readonly RecordValues $values,
        private readonly ActionStates $states,
        private readonly BoundActions $rowActions,
        private readonly BoundActions $toolbarActions,
        private readonly ?Builder $records = null,
        private readonly ?string $namespace = null,
        private readonly ?int $perPage = null,
        private readonly ?string $row = null,
    ) {}

    /** @return array<string, mixed> */
    public function records(): array
    {
        return [...$this->pagination(), 'data' => $this->rows()];
    }

    /** @return array<string, mixed> The page's place in the list, around its records. */
    public function pagination(): array
    {
        $paginator = $this->read();
        /** @var array<string, mixed> $page */
        $page = $paginator->toArray();
        if ($paginator instanceof CursorPaginator) {
            $page = [...$page, ...$this->links('next', $paginator->nextCursor()), ...$this->links('prev', $paginator->previousCursor())];
        }

        return $page;
    }

    /**
     * How many records match, however the list pages, and whether more do than it counts.
     *
     * @return array{int|null, bool} Null for a store that counts none.
     */
    public function count(): array
    {
        $page = $this->read();
        $limit = $page instanceof LengthAwarePaginator ? $this->table->declared->countLimit : RecordNeighbours::most($this->table);
        $count = match (true) {
            $page instanceof LengthAwarePaginator => $page->total(),
            $this->resource->recordStore() !== null => null,
            default => ListRecords::counts([$this->matching()->reorder()], $limit + 1)[0],
        };

        return $limit !== null && $count > $limit ? [$limit, true] : [$count, false];
    }

    /** @return list<ResourceRecord> */
    public function rows(): array
    {
        return $this->rows ??= $this->shown();
    }

    /** @return list<ResourceRecord> */
    private function shown(): array
    {
        $byRecord = array_filter($this->table->columns, fn (Column $column): bool => $this->access->decidesByRecord($this->resource, $column));

        $batched = array_values(array_filter($this->table->columns, fn (Column $column): bool => ! $column->isLazy && $column->load !== null));
        $loaded = $batched === [] ? [] : app(LazyValues::class)->of($this->resource, $batched, $this->models());
        foreach ($this->table->columns as $column) {
            if ($column->column instanceof RelatedTrend) {
                app(RelatedTrends::class)->load($column->column, $this->models());
            }
        }
        $links = app(RelatedCells::class)->of($this->resource, $this->table->columns, $this->models());

        $span = match ($this->asked->layout) {
            ListLayout::Calendar => $this->table->calendar?->span,
            ListLayout::Planner => $this->table->planner?->span,
            default => null,
        };

        return array_map(function (Model $record, int $at) use ($byRecord, $links, $loaded, $span): ResourceRecord {
            $withheld = array_filter($byRecord, fn (Column $column): bool => ! $this->access->shows($this->resource, $column, $record));

            $color = $this->table->declared->recordColor === null ? null : ($this->table->declared->recordColor)($record);

            return $this->values->row($this->resource, $record, array_values(array_diff_key($this->table->columns, $withheld)), $links[$at] ?? [], $color instanceof Color || $color instanceof CustomColor ? $color : null, $this->table->carried(), $loaded[$at] ?? [], $span?->colorOf($record));
        }, $this->models(), array_keys($this->models()));
    }

    /**
     * The rows as a page of their own, for a list that pages by number.
     *
     * @return LengthAwarePaginator<int, ResourceRecord>
     */
    public function page(): LengthAwarePaginator
    {
        $page = $this->read();
        assert($page instanceof LengthAwarePaginator);

        /** @var LengthAwarePaginator<int, ResourceRecord> */
        return (clone $page)->setCollection(new Collection($this->rows()));
    }

    /**
     * The values of the columns that load after the page, of its records or of those that the keys name.
     *
     * @param  list<string>  $keys
     * @return Map<ResourceRecord>
     */
    public function lazyStates(array $keys): Map
    {
        $records = $this->models(...);
        if ($keys !== []) {
            $found = ListRecords::loaded($this->resource, RecordQuery::whereRouteKeysIn($this->base(), $keys), $this->table, $this->asked)->get();
            $records = fn (): array => array_values($found->all());
        }

        return app(LazyValues::class)->byRecord($this->resource, $this->table, $records());
    }

    /** Whether the search engine found more records than the list reads of it. */
    public function isSearchCapped(): bool
    {
        $engine = $this->table->declared->searchEngine;

        return $engine !== null && $this->asked->search !== null && $this->table->searchMode === SearchMode::Engine && app(EngineKeys::class)->isCapped($engine, $this->asked->search);
    }

    /** What the browser asks the next page of a list that scrolls with. */
    public function scroll(): ScrollMetadata
    {
        $page = $this->read();
        assert($page instanceof CursorPaginator);

        return new ScrollMetadata('cursor', $this->asked->seal($page->previousCursor()), $this->asked->seal($page->nextCursor()), $this->asked->toSchema()->cursor ?? 1);
    }

    /** @return list<BoardColumnRecords>|null How many records each column of the board has, or null for another layout. */
    public function boardColumns(): ?array
    {
        $this->read();

        return $this->boardColumns;
    }

    /** @return list<PlannerRow>|null The rows of the planner, or null for another layout. */
    public function plannerRows(): ?array
    {
        return $this->table->planner === null || $this->asked->planner === null || $this->asked->date === null ? null
            : app(BoardLanes::class)->rows($this->table->planner, $this->asked->planner, $this->asked->date);
    }

    /**
     * The parent of each record that has one, null for one that the list doesn't hold. Null for a list that isn't a tree as it
     * is asked: one part of the records, or in another order than the table's own.
     *
     * @return Map<string|null>|null
     */
    public function parents(): ?Map
    {
        $tree = $this->table->tree;
        $page = $this->read();
        if ($tree === null || ! $this->asked->isUntouched($this->table) || ! $page instanceof Paginator || $page->currentPage() > 1 || $page->hasMorePages()) {
            return null;
        }
        $keys = [];
        foreach ($page->items() as $record) {
            $keys[(string) RecordKey::of($record->getAttribute($tree->key))] = (string) RecordKey::of($record->getRouteKey());
        }
        $under = $this->each(fn (Model $record): mixed => $record->getAttribute($tree->parent))->entries;

        return new Map(array_map(fn (mixed $parent): ?string => $keys[(string) RecordKey::of($parent)] ?? null, array_filter($under, fn (mixed $parent): bool => $parent !== null)));
    }

    public function query(): TableQuery
    {
        return $this->asked->toSchema();
    }

    /** @return Map<FilterForm>|null What the filters' forms hold, or null for a table without such a filter. */
    public function filterForms(): ?Map
    {
        $filters = array_filter($this->table->filters, fn (Filter $filter): bool => $filter instanceof FormFilter);
        $forms = [];
        foreach ($filters as $filter) {
            $asked = $this->asked->fields[$filter->name] ?? null;
            $input = $asked === null ? null : $filter->holds($asked);
            if ($input !== null) {
                $values = array_intersect_key(app(PageForm::class)->shown($filter->shownFields(), $input), $asked);
                $values = array_filter($values, fn (mixed $value): bool => $value !== null);
                $forms[$filter->name] = new FilterForm(app(RecordForm::class)->labels($filter->shownFields(), $values, Operation::Create), new Map($values));
            }
        }

        return $filters === [] ? null : new Map($forms);
    }

    /** @return Map<list<FilterIndicator>>|null What the filters keep in their own words, or null for a table without such filters. */
    public function filterIndicators(): ?Map
    {
        $filters = array_filter($this->table->filters, fn (Filter $filter): bool => $filter instanceof FieldsFilter);
        $indicators = [];
        foreach ($filters as $filter) {
            $said = isset($this->asked->fields[$filter->name]) ? $filter->indicators($this->asked->fields[$filter->name]) : null;
            if ($said !== null) {
                $indicators[$filter->name] = $said;
            }
        }

        return $filters === [] ? null : new Map($indicators);
    }

    /** @return list<RecordGroup>|null The groups of the page's records, or null for a list that the query doesn't group. */
    public function groups(bool $withSummaries = true): ?array
    {
        $group = $this->table->group($this->asked->group?->name);
        if ($group === null) {
            return null;
        }
        $runs = [];
        foreach ($this->models() as $at => $record) {
            $key = $group->keyOf($record);
            $last = array_key_last($runs);
            if ($last !== null && $runs[$last][0] === $key) {
                $runs[$last][3]++;
            } else {
                $runs[] = [$key, $group->titleOf($record, $key), $at, 1];
            }
        }

        $summaries = $runs === [] || ! $withSummaries ? null : $this->summaries()?->ofGroups($this->matching(), $group, array_column($runs, 0), function (Builder $related): void {
            app(TenantOwnership::class)->scopeRelated($this->resource, $related);
        });

        return array_map(fn (array $run, int $at): RecordGroup => new RecordGroup($run[3], $run[0], $run[2], $run[1], $summaries[$at] ?? Absent::Property), $runs, array_keys($runs));
    }

    /**
     * What the page's records come to, or null for a list of one page, whose footer is that of all the records.
     *
     * @return Map<ColumnSummary>|null
     */
    public function pageSummaries(): ?Map
    {
        if ($this->resource->recordStore() !== null) {
            return $this->isWhole() ? null : $this->summaries()?->ofRows($this->models());
        }
        $page = $this->read();
        $isPaged = ! $page instanceof CursorPaginator && ($page->previousPageUrl() !== null || $page->hasMorePages());

        return $isPaged ? $this->summaries()?->over($this->base()->whereKey(array_map(fn (Model $record): mixed => $record->getKey(), $this->models()))) : null;
    }

    /** @return Map<ColumnSummary>|null What every record that the list keeps comes to. A store tells it of one page alone. */
    public function allSummaries(): ?Map
    {
        if ($this->resource->recordStore() !== null) {
            return $this->isWhole() ? $this->summaries()?->ofRows($this->models()) : null;
        }

        return $this->summaries()?->over($this->matching());
    }

    public function tableSummaries(): ?TableSummaries
    {
        return $this->summaries() === null ? null : new TableSummaries($this->allSummaries(), $this->pageSummaries() ?? Absent::Property);
    }

    private function isWhole(): bool
    {
        $page = $this->read();

        return $page->previousPageUrl() === null && ! $page->hasMorePages();
    }

    private function summaries(): ?ListSummaries
    {
        return ListSummaries::of($this->table, $this->values);
    }

    /** @return Builder<Model> */
    private function matching(): Builder
    {
        return ListRecords::matching($this->resource, $this->base(), $this->table, $this->asked);
    }

    /** @return Builder<Model> */
    private function base(): Builder
    {
        return $this->records === null ? ListRecords::listed($this->resource, $this->table, $this->asked) : clone $this->records;
    }

    /** @return Map<list<RecordAbility>> */
    public function can(): Map
    {
        return $this->each(fn (Model $record): array => array_values(array_filter(
            RecordAbility::cases(),
            fn (RecordAbility $ability): bool => ! ($ability === RecordAbility::Delete && Trash::holds($record)) && ($ability !== RecordAbility::View || $this->resource->hasViewPage()) && $this->access->allows($this->resource, $ability->value, $record),
        )));
    }

    /** @return Map<Map<RecordActionState>> */
    public function actions(): Map
    {
        $actions = $this->rowActions->all();

        return $this->actions ??= $this->each(fn (Model $record): Map => $this->states->of($this->resource, $actions, $record));
    }

    /** @return Map<list<IconElement>> Those that the records' actions and the values of their icon columns name. */
    public function iconNodes(): Map
    {
        $names = array_map(fn (Column $column): string => $column->name(), array_filter($this->table->columns, fn (Column $column): bool => $column instanceof IconColumn && $column->namesIcon()));
        $values = $names === [] ? [] : array_map(fn (ResourceRecord $row): array => array_intersect_key($row->attributes, array_flip($names)), $this->rows());
        $named = array_filter(Arr::flatten($values), is_string(...));
        $cells = array_map(fn (ResourceRecord $row): Map|Absent => $row->cells, $this->rows());

        return IconDrawings::in($this->actions(), $cells, array_map(IconDrawings::icon(...), array_values($named))) ?? new Map;
    }

    /**
     * Where each row leads, or null where the table itself decides nothing of it.
     *
     * @return Map<string|null>|null
     */
    public function urls(): ?Map
    {
        $url = $this->table->declared->recordUrl;

        if ($url === null && ! $this->resource->hasEditPage()) {
            // The browser would lead a row that the user may update to its edit page.
            return $this->each(fn (Model $record): ?string => $this->access->opens($this->resource, Page::View, $record) ? app(PanelResources::class)->url($this->resource, 'show', $record, isAbsolute: true) : null);
        }

        return $url === null ? null : $this->each(function (Model $record) use ($url): ?string {
            $leads = $url($record);

            return is_string($leads) && $leads !== '' && SafeUrl::isSafe($leads) ? $leads : null;
        });
    }

    /**
     * As `urls()` on a page that isn't the resource's, whose rows lead to the list that opens a simple resource's modal,
     * and nowhere under a parent that they don't name.
     *
     * @return Map<string|null>|null
     */
    public function urlsOutsideTheList(): ?Map
    {
        return match (true) {
            $this->table->declared->recordUrl !== null => $this->urls(),
            $this->resource->parentResource() !== null => $this->each(fn (): ?string => null),
            $this->resource->isSimple() => $this->each(fn (Model $record): ?string => match (true) {
                $this->access->opens($this->resource, Page::Edit, $record) => app(PanelResources::class)->url($this->resource, 'edit', $record, isAbsolute: true),
                $this->access->opens($this->resource, Page::View, $record) => app(PanelResources::class)->url($this->resource, 'show', $record, isAbsolute: true),
                default => null,
            }),
            default => $this->urls(),
        };
    }

    /**
     * The bulk actions that each record allows. One that allows none can't be selected.
     *
     * @return Map<list<string>>
     */
    public function bulkActions(): Map
    {
        return $this->bulk ??= new Map(array_filter($this->each(fn (Model $record): array => $this->states->bulk($this->resource, $this->toolbarActions, $record))->entries));
    }

    /**
     * What each record's version is, where its cells or its place in a tree write or it allows a bulk action that refuses one that changed since.
     *
     * @return Map<string>|null
     */
    public function versions(): ?Map
    {
        if (! $this->resource->hasVersionCheck()) {
            return null;
        }

        $versions = fn (): Map => $this->each(fn (Model $record): string => RecordVersion::tag($this->resource, $record));
        if (! $this->table->declared->isReadOnly && ! ($this->resource instanceof ManagedResource && $this->resource->isReadOnly) && ($this->table->carried() !== [] || $this->table->tree !== null && $this->table->isReorderable || array_any($this->table->columns, fn (Column $column): bool => $column instanceof EditableColumn))) {
            return $versions();
        }
        $versioned = array_map(fn (BoundAction $action): string => $action->name, array_filter($this->toolbarActions->all(), fn (BoundAction $action): bool => $action->isVersioned()));

        return $versioned === [] ? null : new Map(array_filter($versions()->entries, fn (string|int $key): bool => array_intersect($this->bulkActions()->entries[$key] ?? [], $versioned) !== [], ARRAY_FILTER_USE_KEY));
    }

    /**
     * How many records each tab with a badge keeps.
     *
     * @return Map<int>
     */
    public function tabCounts(): Map
    {
        return new Map(ListRecords::counted($this->resource, $this->table));
    }

    /** @return array<string, string|null> */
    private function links(string $to, ?Cursor $cursor): array
    {
        $sealed = $this->asked->seal($cursor);

        return ["{$to}_cursor" => $sealed, "{$to}_page_url" => $sealed === null ? null : $this->urlWith('cursor', $sealed)];
    }

    /**
     * @template TValue
     *
     * @param  callable(Model): TValue  $of
     * @return Map<TValue>
     */
    private function each(callable $of): Map
    {
        $values = [];
        foreach ($this->read()->items() as $record) {
            $values[(string) RecordKey::of($record->getRouteKey())] = $of($record);
        }

        return new Map($values);
    }

    /** @return list<Model> */
    public function models(): array
    {
        return array_values($this->read()->items());
    }

    /** @return LengthAwarePaginator<int, Model>|Paginator<int, Model>|CursorPaginator<int, Model> */
    private function read(): LengthAwarePaginator|Paginator|CursorPaginator
    {
        if ($this->page === null) {
            $this->page = $this->fetched();
            if ($this->resource instanceof ManagedResource) {
                $this->resource->loadJoinRows(array_values($this->page->items()));
            }
        }

        return $this->page;
    }

    /** The page's URL with one part of the list's state, and the rest of the query string as it is. */
    private function urlWith(string $part, string $value): string
    {
        $query = request()->query->all();
        Arr::set($query, $this->namespace === null ? $part : "{$this->namespace}.{$part}", $value);

        return request()->url().'?'.Arr::query($query);
    }

    /**
     * @template TPage of LengthAwarePaginator<int, Model>|Paginator<int, Model>
     *
     * @param  TPage  $page
     * @return TPage
     */
    private function linked(LengthAwarePaginator|Paginator $page): LengthAwarePaginator|Paginator
    {
        $query = request()->query->all();
        Arr::forget($query, $this->namespace === null ? 'page' : "{$this->namespace}.page");

        return $page->appends($query);
    }

    private function pageName(): string
    {
        return $this->namespace === null ? 'page' : "{$this->namespace}[page]";
    }

    /** @return LengthAwarePaginator<int, Model>|Paginator<int, Model>|CursorPaginator<int, Model> */
    private function fetched(): LengthAwarePaginator|Paginator|CursorPaginator
    {
        if ($this->row !== null) {
            $row = ListRecords::loaded($this->resource, RecordQuery::ofRoute($this->resource, $this->row), $this->table, $this->asked)->get();

            return new CursorPaginator($row, max(1, $row->count()), null, ['path' => request()->url()]);
        }
        $store = $this->resource->recordStore();
        if ($store !== null) {
            if ($this->records !== null) {
                throw new LogicException($store::class.' reads its own records, which no query narrows. Filter them in the store.');
            }

            return $this->linked((new StorePages($store))->read($this->table, $this->asked, $this->pageName(), $this->perPage));
        }
        $query = $this->matching();
        $pagination = $this->table->declared->pagination;
        $perPage = $this->perPage ?? $this->table->declared->perPage($this->asked->perPage);
        if ($pagination->isByCursor()) {
            $ordered = ListRecords::sortedForCursor($this->resource, ListRecords::loaded($this->resource, $query, $this->table, $this->asked), $this->table, $this->asked);

            // Without a cursor Laravel reads one from the query string, where anyone writes what they want.
            /** @var CursorPaginator<int, Model> */
            return $ordered->cursorPaginate($perPage, cursorName: Str::random(), cursor: $this->asked->cursor);
        }
        if ($this->asked->layout === ListLayout::Board && $this->table->board !== null) {
            return $this->onBoard($query, $this->table->board, $perPage);
        }
        if ($this->asked->layout === ListLayout::Calendar || $this->asked->layout === ListLayout::Planner) {
            $most = $this->table->declared->maxSelectableRecords;
            $records = $this->ordered(clone $query)->limit($most)->get();

            $limit = $this->table->declared->countLimit;

            return self::whole($records, $records->count() < $most ? $records->count() : max($records->count(), ListRecords::counts([$query], $limit === null ? null : $limit + 1)[0]));
        }
        $asked = $this->asked->page ?? 1;
        if ($pagination === Pagination::Simple || $pagination === Pagination::None) {
            /** @var Paginator<int, Model> $page */
            $page = $this->ordered($query)->simplePaginate($perPage, pageName: $this->pageName(), page: min($asked, self::MAX_PAGE));

            return $this->linked($page);
        }
        $page = (new NumberedPage(
            $query,
            $this->ordered(...),
            fn (Builder $query): ?Builder => ListRecords::sortedKeys($this->resource, $query, $this->table, $this->asked),
            fn (Builder $query): Builder => ListRecords::loaded($this->resource, $query, $this->table, $this->asked),
            $perPage,
            $this->asked->total,
            $this->table->declared->countLimit,
        ))->read(min($asked, self::MAX_PAGE));
        $page->setPageName($this->pageName());

        return $this->linked($page);
    }

    /**
     * The first records of each column, one column after another.
     *
     * @param  Builder<Model>  $query
     * @return LengthAwarePaginator<int, Model>
     */
    private function onBoard(Builder $query, Board $board, int $perPage): LengthAwarePaginator
    {
        $lanes = app(BoardLanes::class)->of($board);
        $kept = array_map(function (BoardLane $lane) use ($query, $board): Builder {
            $kept = clone $query;
            $kept->where($kept->qualifyColumn($board->column->name()), $lane->value);

            return $kept;
        }, $lanes);
        $totals = $kept === [] ? [] : ListRecords::counts(array_map(fn (Builder $query): Builder => clone $query, $kept), ($limit = $this->table->declared->countLimit) === null ? null : $limit + 1);
        $this->boardColumns = array_map(fn (BoardLane $lane, int $total): BoardColumnRecords => new BoardColumnRecords($total, $lane->value, label: $lane->label ?? Absent::Property), $lanes, $totals);
        $records = new Collection;
        foreach ($lanes as $at => $lane) {
            $limit = min($this->asked->limits[$lane->key()] ?? $perPage, $this->table->declared->maxSelectableRecords - $records->count());
            if ($limit > 0 && $totals[$at] > 0) {
                $records = $records->concat($this->ordered($kept[$at])->limit($limit)->get());
            }
        }

        return self::whole($records, array_sum($totals));
    }

    /**
     * @param  Collection<int, Model>  $records
     * @return LengthAwarePaginator<int, Model>
     */
    private static function whole(Collection $records, int $total): LengthAwarePaginator
    {
        return new LengthAwarePaginator($records, $total, max(1, $total), 1, ['path' => request()->url()]);
    }

    /**
     * @param  Builder<Model>  $query
     * @return Builder<Model>
     */
    private function ordered(Builder $query): Builder
    {
        return ListRecords::sorted($this->resource, ListRecords::loaded($this->resource, $query, $this->table, $this->asked), $this->table, $this->asked);
    }
}
