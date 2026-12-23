<?php

declare(strict_types=1);

namespace Docs\Widgets;

// #region widgets/charts/12
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

final class Revenue extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Revenue';
    }

    public function filters(): array
    {
        return ['quarter' => 'Last 13 weeks', 'year' => 'Last 12 months'];
    }

    public function content(Context $context): Chart
    {
        $order = new Columns(Order::class);
        $revenue = Trend::of($context->scope(Order::query()), $order->placed_at);
        $revenue = $context->filter === 'year'
            ? $revenue->per(Interval::Month)->last(12)
            : $revenue->per(Interval::Week)->last(13);

        return Chart::line()->trend('Revenue', $revenue->sum($order->total));
    }
}
// #endregion widgets/charts/12
