<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum CodeKind: string
{
    case TimeZone = 'timeZone';
    case Country = 'country';
    case Currency = 'currency';
    case Language = 'language';
}
