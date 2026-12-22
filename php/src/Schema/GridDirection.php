<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum GridDirection: string
{
    case Row = 'row';
    case Column = 'column';
}
