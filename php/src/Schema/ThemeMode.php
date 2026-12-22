<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ThemeMode: string
{
    case Light = 'light';
    case Dark = 'dark';
    case System = 'system';
}
