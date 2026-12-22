<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum SummaryKind: string
{
    case Sum = 'sum';
    case Average = 'average';
    case Count = 'count';
    case Range = 'range';
    case Custom = 'custom';
}
