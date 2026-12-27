<?php

declare(strict_types=1);

namespace Docs\Widgets\Arranged;

use App\Admin\Widgets\RevenuePerWeek;
use Docs\Widgets\HomeDashboard;
use Halogen\Attributes\Slug;

#[Slug('reports')]
final class ReportsDashboard extends HomeDashboard
{
    public function widgets(): array
    {
        return [RevenuePerWeek::class];
    }

    // #region widgets/dashboards/without-layouts
    public function hasLayouts(): bool
    {
        return false;
    }
    // #endregion widgets/dashboards/without-layouts
}
