<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Models\Subscriber;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Partition;

final class SubscribersByStatus extends ChartWidget
{
    public function heading(Context $context): string
    {
        return __('Subscribers by status');
    }

    public function content(Context $context): Chart
    {
        return Chart::pie()->partition(__('Subscribers'), Partition::by($context->scope(Subscriber::query()), (new Columns(Subscriber::class))->status)->count());
    }
}
