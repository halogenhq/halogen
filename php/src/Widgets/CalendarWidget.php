<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Illuminate\Database\Eloquent\Model;

/**
 * Records of a resource, on the calendar of its table. Only those who may list them and see their dates have it.
 *
 * @template TModel of Model
 *
 * @template-contravariant TFilters of Input = Input
 *
 * @extends ResourceWidget<TModel, TFilters>
 */
abstract class CalendarWidget extends ResourceWidget
{
    /**
     * Which of the records, and the view that it opens on.
     *
     * @param  Context<TFilters>  $context
     * @param  WidgetCalendar<TModel>  $calendar
     * @param  Columns<TModel>  $columns
     * @return WidgetCalendar<TModel>
     */
    public function content(Context $context, WidgetCalendar $calendar, Columns $columns): WidgetCalendar
    {
        return $calendar;
    }

    /** @internal */
    final public function component(): string
    {
        return 'CalendarWidget';
    }

    /** @internal */
    final public function isLoadedWhenVisible(): bool
    {
        return true;
    }

    final protected function shown(Context $context, Columns $columns): WidgetTable
    {
        return $this->content($context, new WidgetCalendar($columns), $columns)->table;
    }
}
