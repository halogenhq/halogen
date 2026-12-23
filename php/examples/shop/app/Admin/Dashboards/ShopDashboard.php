<?php

declare(strict_types=1);

namespace App\Admin\Dashboards;

// #region widgets/dashboards/1
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Halogen\Dashboard;

final class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'view-panel';
    }

    public function slug(): string
    {
        return '';
    }

    public function widgets(): array
    {
        return [
            ShopOverview::make()->eager(),
            RevenuePerWeek::class,
            OrdersByStatus::class,
        ];
    }
}
// #endregion widgets/dashboards/1
