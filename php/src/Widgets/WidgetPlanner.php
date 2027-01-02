<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use BackedEnum;
use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Schema\ListLayout;
use Halogen\Schema\PlannerView;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/**
 * What a `PlannerWidget` shows of its resource's planner.
 *
 * @template TModel of Model
 */
final class WidgetPlanner
{
    /**
     * @internal
     *
     * @var WidgetTable<TModel>
     */
    public private(set) WidgetTable $table;

    /**
     * @internal
     *
     * @param  Columns<TModel>  $of
     */
    public function __construct(Columns $of)
    {
        $this->table = (new WidgetTable($of))->onLayout(ListLayout::Planner);
    }

    /**
     * Opens on another view than the table's planner does.
     *
     * @return $this
     */
    public function view(PlannerView $view): self
    {
        $this->table->onLayout(ListLayout::Planner, $view);

        return $this;
    }

    /**
     * @param  Closure(Builder<TModel>): Builder<TModel>  $narrow
     * @return $this
     */
    public function queryUsing(Closure $narrow): self
    {
        $this->table->queryUsing($narrow);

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
        $this->table->filter($filter, $value);

        return $this;
    }
}
