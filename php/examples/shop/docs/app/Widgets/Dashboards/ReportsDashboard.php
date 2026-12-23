<?php

declare(strict_types=1);

namespace Docs\Widgets\Dashboards;

// #region widgets/dashboards/3
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use Halogen\Dashboard;
use Halogen\Schema\Icon;

final class ReportsDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'view-revenue';
    }

    public function navigationLabel(): string
    {
        return 'Sales reports';
    }

    public function navigationIcon(): Icon
    {
        return Icon::ChartLine;
    }

    public function navigationGroup(): string
    {
        return 'Sales';
    }

    public function navigationSort(): int
    {
        return 3;
    }

    public function widgets(): array
    {
        return [RevenuePerWeek::class, OrdersByStatus::class];
    }
}
// #endregion widgets/dashboards/3
