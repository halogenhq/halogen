<?php

declare(strict_types=1);

namespace Docs\Widgets\Written;

// #region widgets/stats/2
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class Warehouses extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([
            Stat::make('Warehouses', 2),
            Stat::make('Carrier', 'Parcelway'),
        ]);
    }
}
// #endregion widgets/stats/2
