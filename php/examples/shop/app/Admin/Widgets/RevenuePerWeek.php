<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

// #region getting-started/tutorial-actions/dashboard-3
// #region widgets/charts/1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Curve;
use Halogen\Schema\Interval;
use Halogen\Schema\NumberFormat;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

final class RevenuePerWeek extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Revenue per week';
    }

    public function description(Context $context): string
    {
        return 'The last 16 weeks, cancelled orders excluded.';
    }

    public function content(Context $context): Chart
    {
        $order = new Columns(Order::class);
        $paid = $context->scope(Order::query())->whereNot('status', OrderStatus::Cancelled);
        $weeks = Trend::of($paid, $order->placed_at)->per(Interval::Week)->last(16)->sum($order->total);

        return Chart::area()
            ->trend('Revenue', $weeks)
            ->curve(Curve::Smooth)
            ->yAxis(new NumberFormat(currency: 'USD', decimalPlaces: 0));
    }
}
// #endregion widgets/charts/1
// #endregion getting-started/tutorial-actions/dashboard-3
