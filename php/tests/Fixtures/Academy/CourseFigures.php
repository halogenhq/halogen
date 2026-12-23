<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class CourseFigures extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([Stat::make('Letters', strlen($context->record(Course::class)->title))]);
    }
}
