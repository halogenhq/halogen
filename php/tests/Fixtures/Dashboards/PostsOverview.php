<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards;

use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class PostsOverview extends StatsOverviewWidget
{
    public function heading(Context $context): string
    {
        return 'Posts';
    }

    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([Stat::make('Published', 112)]);
    }
}
