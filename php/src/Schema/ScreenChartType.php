<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ScreenChartType: string
{
    case Line = 'line';
    case Bar = 'bar';
    case Area = 'area';
    case Pie = 'pie';
}
