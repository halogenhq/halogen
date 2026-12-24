<?php

declare(strict_types=1);

namespace Docs\Tables\Calendar;

// #region tables/calendar/widget
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\CalendarView;
use Halogen\Widgets\CalendarWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\WidgetCalendar;

/** @extends CalendarWidget<Product> */
final class Sales extends CalendarWidget
{
    protected string $resource = ProductResource::class;

    public function heading(Context $context): string
    {
        return 'Sales';
    }

    public function content(Context $context, WidgetCalendar $calendar, Columns $product): WidgetCalendar
    {
        return $calendar->view(CalendarView::Agenda);
    }
}
// #endregion tables/calendar/widget
