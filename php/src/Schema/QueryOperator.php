<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum QueryOperator: string
{
    case Contains = 'contains';
    case StartsWith = 'starts_with';
    case EndsWith = 'ends_with';
    case Equals = 'equals';
    case IsMin = 'is_min';
    case IsMax = 'is_max';
    case IsAfter = 'is_after';
    case IsBefore = 'is_before';
    case IsDate = 'is_date';
    case IsMonth = 'is_month';
    case IsYear = 'is_year';
    case IsRange = 'is_range';
    case IsTrue = 'is_true';
    case Is = 'is';
    case IsFilled = 'is_filled';
}
