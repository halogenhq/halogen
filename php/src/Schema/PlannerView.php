<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum PlannerView: string
{
    case Day = 'day';
    case Week = 'week';
    case Month = 'month';
}
