<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use BackedEnum;
use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Schema\CalendarView;
use Halogen\Schema\ListLayout;
use Halogen\Schema\PlannerView;
use Halogen\Table\Sort;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;
use SortDirection;

/**
 * What a `TableWidget` shows of its resource's table.
 *
 * @template TModel of Model
 */
final class WidgetTable
{
    /**
     * @internal
     *
     * @var list<string>|null
     */
    public private(set) ?array $columns = null;

    /**
     * @internal
     *
     * @var (Closure(Builder<TModel>): Builder<TModel>)|null
     */
    public private(set) ?Closure $narrow = null;

    /** @internal */
    public private(set) ?Sort $sort = null;

    /**
     * @internal
     *
     * @var array<string, mixed> What the list opens with, as the query string has it.
     */
    public private(set) array $opens = [];

    /** @internal */
    public private(set) ?int $limit = null;

    /** @internal */
    public private(set) bool $isPaginated = true;

    /** @internal */
    public private(set) bool $isSearchable = true;

    /** @internal */
    public private(set) bool $hasRecordActions = false;

    /** @internal What the widget shows in place of the table's rows. */
    public private(set) ?ListLayout $layout = null;

    /**
     * @internal
     *
     * @param  Columns<TModel>  $of
     */
    public function __construct(
        /** @phpstan-ignore property.onlyWritten */
        private readonly Columns $of,
    ) {}

    /**
     * Those of the table's columns to show, in order. One that the list hides until the user shows it is shown, and one that
     * the user may not see isn't.
     *
     * @param  list<string>  $names
     * @return $this
     */
    public function columns(array $names): self
    {
        $this->columns = $names;

        return $this;
    }

    /**
     * @param  Closure(Builder<TModel>): Builder<TModel>  $narrow
     * @return $this
     */
    public function queryUsing(Closure $narrow): self
    {
        $this->narrow = $narrow;

        return $this;
    }

    /**
     * @param  Column<TModel, mixed>  $column
     * @return $this
     */
    public function defaultSort(Column $column, SortDirection $direction = SortDirection::Ascending): self
    {
        $this->sort = $direction === SortDirection::Ascending ? Sort::ascending($column) : Sort::descending($column);

        return $this;
    }

    /**
     * Joins the table's page sizes, up to its `maxSelectableRecords()`.
     *
     * @return $this
     */
    public function perPage(int $size): self
    {
        $this->opens['per_page'] = (string) $size;

        return $this;
    }

    /**
     * The first records alone, a page of them unless `limit()` says how many.
     *
     * @return $this
     */
    public function withoutPagination(): self
    {
        $this->isPaginated = false;

        return $this;
    }

    /** @return $this */
    public function limit(int $records): self
    {
        if ($records < 1) {
            throw new InvalidArgumentException("A table widget shows {$records} records. Give `limit()` one or more.");
        }

        $this->limit = $records;

        return $this->withoutPagination();
    }

    /**
     * Leaves out the table's search and those of its columns.
     *
     * @return $this
     */
    public function withoutSearch(): self
    {
        $this->isSearchable = false;

        return $this;
    }

    /**
     * Opens on a tab of the table.
     *
     * @return $this
     */
    public function tab(string $name): self
    {
        $this->opens['tab'] = $name;

        return $this;
    }

    /**
     * Opens with a filter of the table.
     *
     * @param  Column<TModel, mixed>|string  $filter  The filter's column, or its name.
     * @param  string|int|bool|BackedEnum|list<string|int|BackedEnum>  $value
     * @return $this
     */
    public function filter(Column|string $filter, string|int|bool|BackedEnum|array $value): self
    {
        $filters = $this->opens['filter'] ?? [];
        $this->opens['filter'] = [...(is_array($filters) ? $filters : []), $filter instanceof Column ? $filter->name() : $filter => ListUrl::text($value)];

        return $this;
    }

    /**
     * @internal
     *
     * @return $this
     */
    public function onLayout(ListLayout $layout, CalendarView|PlannerView|null $view = null): self
    {
        $this->layout = $layout;
        // Each layout's view goes by the layout's name.
        $this->opens[$layout->value] = $view?->value;

        return $this;
    }

    /**
     * Offers the table's record actions on each row.
     *
     * @return $this
     */
    public function recordActions(): self
    {
        $this->hasRecordActions = true;

        return $this;
    }
}
