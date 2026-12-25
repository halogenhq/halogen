<?php

declare(strict_types=1);

namespace Docs\Widgets\Written;

// #region widgets/charts/2
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Dataset;

final class OrdersPerDay extends ChartWidget
{
    public function content(Context $context): Chart
    {
        return Chart::bar()
            ->labels(['Mon', 'Tue', 'Wed'])
            ->dataset(Dataset::make('Orders', [12, 9, 15]));
    }
}
// #endregion widgets/charts/2
