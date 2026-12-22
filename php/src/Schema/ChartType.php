<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ChartType: string
{
    case Line = 'line';
    case Bar = 'bar';
    case Area = 'area';
    case Pie = 'pie';
    case Doughnut = 'doughnut';
    case Radar = 'radar';
    case PolarArea = 'polarArea';
    case Scatter = 'scatter';
    case Bubble = 'bubble';
}
