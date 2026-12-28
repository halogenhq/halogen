<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Illuminate\Database\Eloquent\Model;

/**
 * Records of a resource, in its table. Only those who may list them see it.
 *
 * @template TModel of Model
 *
 * @template-contravariant TFilters of Input = Input
 *
 * @extends ResourceWidget<TModel, TFilters>
 */
abstract class TableWidget extends ResourceWidget
{
    /**
     * Which of the records, and how many.
     *
     * @param  Context<TFilters>  $context
     * @param  WidgetTable<TModel>  $table
     * @param  Columns<TModel>  $columns
     * @return WidgetTable<TModel>
     */
    abstract public function content(Context $context, WidgetTable $table, Columns $columns): WidgetTable;

    /** @internal */
    final public function component(): string
    {
        return 'TableWidget';
    }

    final protected function shown(Context $context, Columns $columns): WidgetTable
    {
        return $this->content($context, new WidgetTable($columns), $columns);
    }
}
