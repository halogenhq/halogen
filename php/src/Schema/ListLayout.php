<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ListLayout: string
{
    case Board = 'board';
    case Calendar = 'calendar';
    case Planner = 'planner';
}
