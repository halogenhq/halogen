<?php

declare(strict_types=1);

namespace Docs\Widgets\OnResources;

// #region widgets/dashboards/table-query
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class OrderValue extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $orders = $context->scope(Order::query());

        if ($context->tableQuery()?->tab === 'pending') {
            $orders->where('status', OrderStatus::Pending);
        }

        return StatsOverview::make([
            Stat::sum('Order value', $orders, (new Columns(Order::class))->total)->money('USD'),
        ]);
    }
}
// #endregion widgets/dashboards/table-query
