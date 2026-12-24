<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Programme;

use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class PostFigures extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([Stat::make('Posts', Post::query()->count())]);
    }
}
