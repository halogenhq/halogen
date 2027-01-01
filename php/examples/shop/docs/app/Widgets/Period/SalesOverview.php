<?php

declare(strict_types=1);

namespace Docs\Widgets\Period;

// #region widgets/dashboards/period-stat
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Halogen\Widgets\Trend;

/** @extends StatsOverviewWidget<SalesFilters> */
final class SalesOverview extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        [$from, $to] = $context->filters->days();
        $orders = $context->scope(Order::query());
        $placed = (new Columns(Order::class))->placed_at;
        $days = Trend::of($orders, $placed)->per(Interval::Day)->between($from, $to)->count();

        return StatsOverview::make([
            Stat::count('Orders', $orders)->compareBetween($placed, $from, $to)->chart($days),
        ]);
    }
}
// #endregion widgets/dashboards/period-stat
