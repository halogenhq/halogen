<?php

declare(strict_types=1);

namespace Docs\Widgets\Filters;

// #region widgets/dashboards/6
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

/** @extends ChartWidget<ReportFilters> */
final class DailyRevenue extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Revenue per day';
    }

    public function content(Context $context): Chart
    {
        [$from, $to] = $context->filters->days();
        $order = new Columns(Order::class);
        $paid = $context->scope(Order::query())->whereNot('status', OrderStatus::Cancelled);
        $days = Trend::of($paid, $order->placed_at)->per(Interval::Day)->between($from, $to)->sum($order->total);

        return Chart::bar()->trend('Revenue', $days);
    }
}
// #endregion widgets/dashboards/6
