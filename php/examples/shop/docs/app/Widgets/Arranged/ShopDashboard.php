<?php

declare(strict_types=1);

namespace Docs\Widgets\Arranged;

use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Docs\Widgets\HomeDashboard;

final class ShopDashboard extends HomeDashboard
{
    // #region widgets/dashboards/hidden-by-default
    public function widgets(): array
    {
        return [
            ShopOverview::class,
            RevenuePerWeek::class,
            OrdersByStatus::make()->hiddenByDefault(),
        ];
    }
    // #endregion widgets/dashboards/hidden-by-default
}
