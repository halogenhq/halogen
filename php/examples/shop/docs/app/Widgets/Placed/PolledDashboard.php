<?php

declare(strict_types=1);

namespace Docs\Widgets\Placed;

use Docs\Widgets\HomeDashboard;
use Docs\Widgets\OrdersToShip;

final class PolledDashboard extends HomeDashboard
{
    // #region widgets/index/write-a-widget-7
    public function widgets(): array
    {
        return [OrdersToShip::make()->poll(60)];
    }
    // #endregion widgets/index/write-a-widget-7
}
