<?php

declare(strict_types=1);

namespace Docs\Widgets;

use App\Models\Order;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class ShippingQueue extends StatsOverviewWidget
{
    // #region widgets/index/write-a-widget-4
    public function name(): string
    {
        return 'orders-to-ship';
    }
    // #endregion widgets/index/write-a-widget-4

    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([Stat::count('Orders', $context->scope(Order::query()))]);
    }
}
