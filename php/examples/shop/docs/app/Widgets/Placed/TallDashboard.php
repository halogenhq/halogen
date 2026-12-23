<?php

declare(strict_types=1);

namespace Docs\Widgets\Placed;

use App\Admin\Widgets\RevenuePerWeek;
use Docs\Widgets\HomeDashboard;

final class TallDashboard extends HomeDashboard
{
    // #region widgets/index/placeholder-height
    public function widgets(): array
    {
        return [RevenuePerWeek::make()->placeholderHeight(400)];
    }
    // #endregion widgets/index/placeholder-height
}
