<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum SidebarCollapsible: string
{
    case Icon = 'icon';
    case Offcanvas = 'offcanvas';
    case None = 'none';
}
