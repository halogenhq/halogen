<?php

declare(strict_types=1);

namespace Docs\Widgets\Heading;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Illuminate\Support\Facades\Auth;

final class OrdersToShip extends StatsOverviewWidget
{
    // #region widgets/index/write-a-widget-3
    public function heading(Context $context): string
    {
        return 'To ship, '.Auth::user()?->name;
    }

    public function description(Context $context): string
    {
        return "Orders that haven't left the warehouse.";
    }
    // #endregion widgets/index/write-a-widget-3

    public function content(Context $context): StatsOverview
    {
        $orders = $context->scope(Order::query());

        return StatsOverview::make([
            Stat::count('Pending', $orders->clone()->where('status', OrderStatus::Pending)),
            Stat::count('Processing', $orders->clone()->where('status', OrderStatus::Processing)),
        ]);
    }
}
