<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\RelatedColumn;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Map;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\TableQuery;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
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
     * @param  list<Column>  $columns
     */
    public function __construct(
        private readonly Resource $resource,
        private readonly array $columns,
        private readonly Request $request,
        private readonly ResourceAccess $access,
        private readonly RecordValues $values,
        private readonly PanelResources $resources,
    ) {}

    /** @return array<string, mixed> */
    public function records(): array
    {
        $byRecord = array_filter($this->columns, fn (Column $column): bool => $this->access->decidesByRecord($this->resource, $column));

        /** @var array<string, mixed> $page */
        $page = $this->page()->toArray();

        return [...$page, 'data' => array_map(function (Model $record) use ($byRecord) {
            $withheld = array_filter($byRecord, fn (Column $column): bool => ! $this->access->shows($this->resource, $column, $record));

            return $this->values->row($this->resource, $record, array_values(array_diff_key($this->columns, $withheld)));
        }, $this->page()->items())];
    }

    public function query(): TableQuery
    {
        return new TableQuery(
            cursor: null,
            filters: new Map,
            group: null,
            page: $this->page()->currentPage(),
            perPage: $this->page()->perPage(),
            search: null,
            searchColumns: new Map,
            sort: [],
            tab: null,
        );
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
        $perPage = $this->request->integer('per_page');
        $relations = array_map(
            fn (Column $column): ?string => $column->column instanceof RelatedColumn ? $column->column->relation() : null,
            $this->columns,
        );
        $query = $this->resource->scopedQuery();

        /** @var LengthAwarePaginator<int, Model> $page */
        $page = $query->with(array_values(array_unique(array_filter($relations))))
            // Without an order, an engine may show a record on two pages and another on none.
            ->orderBy($query->getModel()->getQualifiedKeyName())
            ->paginate(in_array($perPage, self::PER_PAGE, true) ? $perPage : self::PER_PAGE[0]);

        return $this->page = $page->withQueryString();
    }
}
