<?php

declare(strict_types=1);

namespace Docs\Tutorial\Dashboard;

// #region getting-started/tutorial-actions/dashboard-1
use App\Enums\OrderStatus;
use App\Models\Customer;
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

class ShopOverview extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $order = new Columns(Order::class);
        $customer = new Columns(Customer::class);
        $paid = $context->scope(Order::query())->whereNot('status', OrderStatus::Cancelled);
        $customers = $context->scope(Customer::query());
        $sales = Trend::of($paid, $order->placed_at)->per(Interval::Day)->last(30);
        $signups = Trend::of($customers, $customer->created_at)->per(Interval::Day)->last(30);

        return StatsOverview::make([
            Stat::sum('Revenue', $paid, $order->total)
                ->comparePrevious($order->placed_at, 30)
                ->money('USD')
                ->icon(Icon::DollarSign)
                ->chartColor(Color::Success)
                ->chart($sales->sum($order->total)),
            Stat::count('New orders', $paid)
                ->comparePrevious($order->placed_at, 30)
                ->icon(Icon::ShoppingCart)
                ->chartColor(Color::Primary)
                ->chart($sales->count()),
            Stat::count('New customers', $customers)
                ->comparePrevious($customer->created_at, 30)
                ->icon(Icon::UserPlus)
                ->chartColor(Color::Info)
                ->chart($signups->count()),
            Stat::avg('Average order', $paid, $order->total)
                ->comparePrevious($order->placed_at, 30)
                ->money('USD')
                ->icon(Icon::Receipt)
                ->chartColor(Color::Warning)
                ->chart($sales->avg($order->total)),
        ]);
    }
}
// #endregion getting-started/tutorial-actions/dashboard-1
