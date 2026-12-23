<?php

declare(strict_types=1);

namespace Docs\Widgets\Actions;

use App\Admin\Widgets\RevenuePerWeek;
use Halogen\Dashboard;

final class ReportsDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'view-revenue';
    }

    // #region widgets/dashboards/8
    public function headerActions(): array
    {
        return [CancelUnpaidOrders::class];
    }
    // #endregion widgets/dashboards/8

    public function widgets(): array
    {
        return [RevenuePerWeek::class];
    }
}
