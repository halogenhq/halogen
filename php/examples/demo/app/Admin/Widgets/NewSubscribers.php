<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Admin\Dashboards\DashboardFilters;
use App\Models\Subscriber;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

/** @extends ChartWidget<DashboardFilters> */
final class NewSubscribers extends ChartWidget
{
    public function heading(Context $context): string
    {
        return __('New subscribers');
    }

    public function content(Context $context): Chart
    {
        $days = Trend::of($context->scope(Subscriber::query()), (new Columns(Subscriber::class))->created_at)
            ->between(...$context->filters->days())
            ->count();

        return Chart::line()->trend(__('Subscribers'), $days);
    }
}
