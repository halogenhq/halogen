<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards;

use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class PendingComments extends StatsOverviewWidget
{
    public function heading(Context $context): string
    {
        return 'Comments';
    }

    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([Stat::make('Pending', 4)]);
    }
}
