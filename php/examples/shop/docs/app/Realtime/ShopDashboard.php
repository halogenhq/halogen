<?php

declare(strict_types=1);

namespace Docs\Realtime;

// #region panels/realtime/live-data-6
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use App\Models\Order;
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
            ShopOverview::make()->eager()->live(Order::class),
            OrdersByStatus::make()->live(Order::class),
            RevenuePerWeek::class,
        ];
    }
}
// #endregion panels/realtime/live-data-6
