<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum DatabaseNotificationsPosition: string
{
    case Topbar = 'topbar';
    case Sidebar = 'sidebar';
}
