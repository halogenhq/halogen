<?php

declare(strict_types=1);

namespace Docs\Widgets;

use Halogen\Attributes\Slug;
use Halogen\Dashboard;

#[Slug('')]
abstract class HomeDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }
}
