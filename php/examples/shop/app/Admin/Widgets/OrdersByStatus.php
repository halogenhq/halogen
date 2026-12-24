<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

// #region getting-started/tutorial-actions/dashboard-5
// #region widgets/charts/3
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Partition;

final class OrdersByStatus extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Orders by status';
    }

    public function description(Context $context): string
    {
        return 'Placed in the last 30 days.';
    }

    public function content(Context $context): Chart
    {
        $orders = $context->scope(Order::query())->where('placed_at', '>=', now()->subDays(30));
        $statuses = Partition::by($orders, (new Columns(Order::class))->status)->count();

        return Chart::doughnut()->partition('Orders', $statuses);
    }
}
// #endregion widgets/charts/3
// #endregion getting-started/tutorial-actions/dashboard-5
