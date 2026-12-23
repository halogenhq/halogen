<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Radio;

use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class ParcelFigures extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([Stat::make('Parcels', Order::query()->count())]);
    }
}
