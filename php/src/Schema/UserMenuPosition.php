<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum UserMenuPosition: string
{
    case Sidebar = 'sidebar';
    case Topbar = 'topbar';
}
