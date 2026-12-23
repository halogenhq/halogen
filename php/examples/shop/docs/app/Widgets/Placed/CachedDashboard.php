<?php

declare(strict_types=1);

namespace Docs\Widgets\Placed;

use App\Admin\Widgets\RevenuePerWeek;
use Docs\Widgets\HomeDashboard;

final class CachedDashboard extends HomeDashboard
{
    // #region widgets/index/write-a-widget-8
    public function widgets(): array
    {
        return [RevenuePerWeek::make()->cache(600, 3600)];
    }
    // #endregion widgets/index/write-a-widget-8
}
