<?php

declare(strict_types=1);

namespace Docs\Widgets;

use Halogen\Dashboard;

abstract class HomeDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function slug(): string
    {
        return '';
    }
}
