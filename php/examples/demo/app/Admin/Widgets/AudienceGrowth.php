<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Models\Subscriber;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

final class AudienceGrowth extends ChartWidget
{
    public function heading(Context $context): string
    {
        return __('Audience growth');
    }

    public function filters(): array
    {
        return ['last_year' => __('Last 12 months'), 'yearly' => __('By year')];
    }

    public function content(Context $context): Chart
    {
        $subscribers = Trend::of($context->scope(Subscriber::query()), (new Columns(Subscriber::class))->created_at);
        $periods = $context->filter === 'yearly' ? $subscribers->per(Interval::Year)->last(10) : $subscribers->per(Interval::Month)->last(12);

        return Chart::area()->trend(__('Subscribers'), $periods->count());
    }
}
