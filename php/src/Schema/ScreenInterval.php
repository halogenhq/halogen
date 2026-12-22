<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ScreenInterval: string
{
    case Day = 'day';
    case Week = 'week';
    case Month = 'month';
    case Year = 'year';
}
