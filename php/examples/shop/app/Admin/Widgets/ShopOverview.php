<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

// #region widgets/stats/1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Interval;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Halogen\Widgets\Trend;

final class ShopOverview extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $order = new Columns(Order::class);
        $paid = $context->scope(Order::query())->whereNot('status', OrderStatus::Cancelled);
        $revenue = Trend::of($paid, $order->placed_at)->per(Interval::Day)->last(30)->sum($order->total);

        return StatsOverview::make([
            Stat::sum('Revenue', $paid, $order->total)
                ->comparePrevious($order->placed_at, 30)
                ->money('USD')
                ->icon(Icon::DollarSign)
                ->chartColor(Color::Success)
                ->chart($revenue),
            Stat::count('New orders', $paid)
                ->comparePrevious($order->placed_at, 30)
                ->icon(Icon::ShoppingCart),
        ]);
    }
}
// #endregion widgets/stats/1
