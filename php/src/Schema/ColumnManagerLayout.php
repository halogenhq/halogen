<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ColumnManagerLayout: string
{
    case Dropdown = 'dropdown';
    case Modal = 'modal';
}
