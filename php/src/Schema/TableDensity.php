<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum TableDensity: string
{
    case Compact = 'compact';
    case Comfortable = 'comfortable';
}
