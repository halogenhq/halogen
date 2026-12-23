<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Icons\IconDrawings;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\IconElement;
use Halogen\Schema\Map;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\ResourceRecord;
use Halogen\Schema\TableQuery;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\IconColumn;
use Halogen\Table\Pagination;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Pagination\Cursor;
use Illuminate\Pagination\CursorPaginator;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Pagination\Paginator;
use Illuminate\Support\Arr;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;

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

    /** @var Map<Map<RecordActionState>>|null */
    private ?Map $actions = null;

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Builder<Model>|null  $records  Fewer of the resource's records, already in the user's reach.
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
    ) {}

    /** @return array<string, mixed> */
    public function records(): array
    {
        /** @var array<string, mixed> $page */
        $page = $this->read()->toArray();
        if ($this->read() instanceof CursorPaginator) {
            $page = [...$page, ...$this->links('next', $this->read()->nextCursor()), ...$this->links('prev', $this->read()->previousCursor())];
        }

        return [...$page, 'data' => $this->rows()];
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

        return array_map(function (Model $record) use ($byRecord): ResourceRecord {
            $withheld = array_filter($byRecord, fn (Column $column): bool => ! $this->access->shows($this->resource, $column, $record));

            return $this->values->row($this->resource, $record, array_values(array_diff_key($this->table->columns, $withheld)));
        }, $this->models());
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

    public function query(): TableQuery
    {
        return $this->asked->toSchema();
    }

    /** @return Map<list<RecordAbility>> */
    public function can(): Map
    {
        return $this->each(fn (Model $record): array => array_values(array_filter(
            RecordAbility::cases(),
            fn (RecordAbility $ability): bool => $this->access->allows($this->resource, $ability->value, $record),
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

        return IconDrawings::in($this->actions(), array_map(Icon::tryFrom(...), array_values($named))) ?? new Map;
    }

    /**
     * The bulk actions that each record allows. One that allows none can't be selected.
     *
     * @return Map<list<string>>
     */
    public function bulkActions(): Map
    {
        return new Map(array_filter($this->each(fn (Model $record): array => $this->states->bulk($this->resource, $this->toolbarActions, $record))->entries));
    }

    /**
     * What each record's version is, for a bulk action that refuses one that changed since.
     *
     * @return Map<int|string>|null
     */
    public function versions(): ?Map
    {
        return array_any($this->toolbarActions->all(), fn (BoundAction $action): bool => $action->isVersioned())
            ? $this->each(fn (Model $record): int|string => RecordVersion::of($this->resource, $record))
            : null;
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

        return ["{$to}_cursor" => $sealed, "{$to}_page_url" => $sealed === null ? null : request()->fullUrlWithQuery(['cursor' => $sealed])];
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
        return $this->page ??= $this->fetched();
    }

    /** @return LengthAwarePaginator<int, Model>|Paginator<int, Model>|CursorPaginator<int, Model> */
    private function fetched(): LengthAwarePaginator|Paginator|CursorPaginator
    {
        $query = ListRecords::matching($this->resource, $this->records ?? $this->resource->scopedQuery(), $this->table, $this->asked);
        $pagination = $this->table->declared->pagination;
        $perPage = $this->asked->perPage ?? $this->table->declared->defaultPageSize();

        if ($pagination === Pagination::Cursor) {
            $ordered = ListRecords::sortedForCursor($this->resource, ListRecords::loaded($this->resource, $query, $this->table), $this->table, $this->asked);

            // Without a cursor Laravel reads one from the query string, where anyone writes what they want.
            /** @var CursorPaginator<int, Model> */
            return $ordered->cursorPaginate($perPage, cursorName: Str::random(), cursor: $this->asked->cursor);
        }
        $asked = $this->asked->page ?? 1;
        if ($pagination === Pagination::Simple) {
            /** @var Paginator<int, Model> $page */
            $page = $this->ordered($query)->simplePaginate($perPage, page: min($asked, self::MAX_PAGE));

            return $page->withQueryString();
        }
        $total = $query->toBase()->getCountForPagination();

        /** @var LengthAwarePaginator<int, Model> $page */
        $page = $this->ordered($query)
            // Past the last page is the last, since the records that filled one may be gone.
            ->paginate($perPage, page: min($asked, max(1, intdiv($total + $perPage - 1, $perPage))), total: $total);

        return $page->withQueryString();
    }

    /**
     * @param  Builder<Model>  $query
     * @return Builder<Model>
     */
    private function ordered(Builder $query): Builder
    {
        return ListRecords::sorted($this->resource, ListRecords::loaded($this->resource, $query, $this->table), $this->table, $this->asked);
    }
}
