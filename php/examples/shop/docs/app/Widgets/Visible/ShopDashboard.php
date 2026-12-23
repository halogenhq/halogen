<?php

declare(strict_types=1);

namespace Docs\Widgets\Visible;

// #region widgets/index/write-a-widget-6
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
            ShopOverview::make()->eager()->visibleFor('view-revenue'),
            RevenuePerWeek::make()->visibleFor('view-revenue'),
            OrdersByStatus::class,
        ];
    }
}
// #endregion widgets/index/write-a-widget-6
