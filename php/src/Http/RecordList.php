<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\RelatedColumn;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Map;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\ResourceRecord;
use Halogen\Schema\TableQuery;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Support\Collection;

/**
 * A page of a resource's list, read once for the props that share it.
 *
 * @internal
 */
final class RecordList
{
    /** The sizes that a user chooses a page from, of which the first is the default. */
    public const array PER_PAGE = [10, 25, 50, 100];

    /** @var LengthAwarePaginator<int, Model>|null */
    private ?LengthAwarePaginator $page = null;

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
        private readonly PanelResources $resources,
        private readonly ?Builder $records = null,
    ) {}

    /** @return array<string, mixed> */
    public function records(): array
    {
        /** @var array<string, mixed> $page */
        $page = $this->rows()->toArray();

        return $page;
    }

    /** @return LengthAwarePaginator<int, ResourceRecord> */
    public function rows(): LengthAwarePaginator
    {
        $byRecord = array_filter($this->table->columns, fn (Column $column): bool => $this->access->decidesByRecord($this->resource, $column));
        $row = function (Model $record) use ($byRecord): ResourceRecord {
            $withheld = array_filter($byRecord, fn (Column $column): bool => ! $this->access->shows($this->resource, $column, $record));

            return $this->values->row($this->resource, $record, array_values(array_diff_key($this->table->columns, $withheld)));
        };
        $rows = clone $this->page();
        /** @var LengthAwarePaginator<int, ResourceRecord> $rows */
        $rows->setCollection(new Collection(array_map($row, $this->models())));

        return $rows;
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
        return $this->each(fn (Model $record): Map => new Map(array_filter([
            'edit' => $this->access->allows($this->resource, 'update', $record) ? new RecordActionState(url: $this->resources->url($this->resource, 'edit', $record)) : null,
            'delete' => $this->access->allows($this->resource, 'delete', $record) ? new RecordActionState : null,
        ])));
    }

    /**
     * The bulk actions that each record allows. One that allows none can't be selected.
     *
     * @return Map<list<string>>
     */
    public function bulkActions(): Map
    {
        return new Map(array_filter($this->each(
            fn (Model $record): array => $this->access->allows($this->resource, 'delete', $record) ? ['delete'] : [],
        )->entries));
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
        foreach ($this->page()->items() as $record) {
            $values[(string) RecordKey::of($record->getRouteKey())] = $of($record);
        }

        return new Map($values);
    }

    /** @return list<Model> */
    public function models(): array
    {
        return array_values($this->page()->items());
    }

    /** @return LengthAwarePaginator<int, Model> */
    private function page(): LengthAwarePaginator
    {
        if ($this->page !== null) {
            return $this->page;
        }
        $relations = array_map(
            fn (Column $column): ?string => $column->column instanceof RelatedColumn ? $column->column->relation() : null,
            $this->table->columns,
        );
        $query = ListRecords::matching($this->records ?? $this->resource->scopedQuery(), $this->table, $this->asked);
        $perPage = $this->asked->perPage ?? self::PER_PAGE[0];
        $total = $query->toBase()->getCountForPagination();
        // Past the last page is the last, since the records that filled one may be gone.
        $number = min($this->asked->page ?? 1, max(1, intdiv($total + $perPage - 1, $perPage)));

        /** @var LengthAwarePaginator<int, Model> $page */
        $page = ListRecords::sorted($query, $this->table, $this->asked)
            ->with(array_values(array_unique(array_filter($relations))))
            ->paginate($perPage, page: $number, total: $total);

        return $this->page = $page->withQueryString();
    }
}
