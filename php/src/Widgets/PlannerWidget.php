<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Illuminate\Database\Eloquent\Model;

/**
 * Records of a resource, on the planner of its table. Only those who may list them and see their dates and their rows have it.
 *
 * @template TModel of Model
 *
 * @template-contravariant TFilters of Input = Input
 *
 * @extends ResourceWidget<TModel, TFilters>
 */
abstract class PlannerWidget extends ResourceWidget
{
    /**
     * Which of the records, and the view that it opens on.
     *
     * @param  Context<TFilters>  $context
     * @param  WidgetPlanner<TModel>  $planner
     * @param  Columns<TModel>  $columns
     * @return WidgetPlanner<TModel>
     */
    public function content(Context $context, WidgetPlanner $planner, Columns $columns): WidgetPlanner
    {
        return $planner;
    }

    /** @internal */
    final public function component(): string
    {
        return 'PlannerWidget';
    }

    /** @internal */
    final public function isLoadedWhenVisible(): bool
    {
        return true;
    }

    final protected function shown(Context $context, Columns $columns): WidgetTable
    {
        return $this->content($context, new WidgetPlanner($columns), $columns)->table;
    }
}
