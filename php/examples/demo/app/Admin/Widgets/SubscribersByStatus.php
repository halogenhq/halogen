<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Admin\SubscriberResource;
use App\Models\Subscriber;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\Partition;

final class SubscribersByStatus extends ChartWidget
{
    public function heading(Context $context): string
    {
        return __('Subscribers by status');
    }

    public function content(Context $context): Chart
    {
        $subscriber = new Columns(Subscriber::class);
        $statuses = Partition::by($context->scope(Subscriber::query()), $subscriber->status)
            ->urlUsing(fn (string $status): ListUrl => ListUrl::to(SubscriberResource::class)->filter($subscriber->status, $status))
            ->count();

        return Chart::pie()->partition(__('Subscribers'), $statuses);
    }
}
