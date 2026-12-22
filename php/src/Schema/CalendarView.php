<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum CalendarView: string
{
    case Month = 'month';
    case Week = 'week';
    case Day = 'day';
    case Agenda = 'agenda';
}
