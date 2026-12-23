<?php

declare(strict_types=1);

namespace Docs\Production;

use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Docs\Widgets\HomeDashboard;

final class ShopDashboard extends HomeDashboard
{
    // #region test-and-deploy/performance/2
    public function widgets(): array
    {
        return [
            ShopOverview::make()->eager(),
            RevenuePerWeek::make()->cache(fresh: 600, stale: 3600),
            OrdersByStatus::make(),
        ];
    }
    // #endregion test-and-deploy/performance/2
}
