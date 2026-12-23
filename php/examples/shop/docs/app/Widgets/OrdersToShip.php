<?php

declare(strict_types=1);

namespace Docs\Widgets;

// #region widgets/index/write-a-widget-2
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class OrdersToShip extends StatsOverviewWidget
{
    public function heading(Context $context): string
    {
        return 'To ship';
    }

    public function content(Context $context): StatsOverview
    {
        $orders = $context->scope(Order::query());

        return StatsOverview::make([
            Stat::count('Pending', $orders->clone()->where('status', OrderStatus::Pending))
                ->icon(Icon::Clock)
                ->url(ListUrl::to(OrderResource::class)->tab('pending')),
            Stat::count('Processing', $orders->clone()->where('status', OrderStatus::Processing))
                ->icon(Icon::Package)
                ->url(ListUrl::to(OrderResource::class)->tab('processing')),
        ]);
    }
}
// #endregion widgets/index/write-a-widget-2
