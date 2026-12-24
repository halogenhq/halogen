<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

use Halogen\Eloquent\Columns;
use Halogen\Schema\CalendarView;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Widgets\CalendarWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\WidgetCalendar;
use Illuminate\Database\Eloquent\Builder;

/** @extends CalendarWidget<Repair> */
final class Appointments extends CalendarWidget
{
    protected string $resource = RepairResource::class;

    public function content(Context $context, WidgetCalendar $calendar, Columns $repair): WidgetCalendar
    {
        return $calendar->view(CalendarView::Day)->filter($repair->paid, true)
            ->queryUsing(fn (Builder $repairs): Builder => $repairs->where('title', '!=', 'Private'));
    }
}
