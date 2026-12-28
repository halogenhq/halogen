<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Admin\Dashboards\DashboardFilters;
use App\Admin\SubscriberResource;
use App\Models\Subscriber;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\ListUrl;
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
        $subscriber = new Columns(Subscriber::class);
        $days = Trend::of($context->scope(Subscriber::query()), $subscriber->created_at)
            ->between(...$context->filters->days())
            ->urlUsing(fn (string $day): ListUrl => ListUrl::to(SubscriberResource::class)->filter($subscriber->created_at, $day))
            ->count();

        return Chart::line()->trend(__('Subscribers'), $days);
    }
}
