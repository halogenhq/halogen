<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Resource;
use Halogen\Schema\Map;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\TableQuery;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Pagination\LengthAwarePaginator;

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
    ) {}

    /** @return array<string, mixed> */
    public function records(): array
    {
        $byRecord = array_filter($this->table->columns, fn (Column $column): bool => $this->access->decidesByRecord($this->resource, $column));

        /** @var array<string, mixed> $page */
        $page = $this->page()->toArray();

        return [...$page, 'data' => array_map(function (Model $record) use ($byRecord) {
            $withheld = array_filter($byRecord, fn (Column $column): bool => ! $this->access->shows($this->resource, $column, $record));

            return $this->values->row($this->resource, $record, array_values(array_diff_key($this->table->columns, $withheld)));
        }, $this->page()->items())];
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

        return $this->each(fn (Model $record): Map => $this->states->of($this->resource, $actions, $record));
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
     * @return Map<string>|null
     */
    public function versions(): ?Map
    {
        return array_any($this->toolbarActions->all(), fn (BoundAction $action): bool => $action->isVersioned())
            ? $this->each(fn (Model $record): string => RecordVersion::of($this->resource, $record))
            : null;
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
        $query = ListRecords::matching($this->resource, $this->table, $this->asked);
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
