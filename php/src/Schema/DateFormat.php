<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum DateFormat: string
{
    case Date = 'date';
    case DateTime = 'dateTime';
    case Time = 'time';
    case Since = 'since';
}
