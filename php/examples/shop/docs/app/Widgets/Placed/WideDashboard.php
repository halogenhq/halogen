<?php

declare(strict_types=1);

namespace Docs\Widgets\Placed;

use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use Docs\Widgets\HomeDashboard;
use Halogen\Schema\ContainerSize;

final class WideDashboard extends HomeDashboard
{
    // #region widgets/dashboards/responsive-spans
    public function columns(): int
    {
        return 4;
    }

    public function widgets(): array
    {
        return [
            RevenuePerWeek::make()->columnSpan(['default' => 4, '4xl' => 3]),
            OrdersByStatus::make()->visibleFrom(ContainerSize::Md),
        ];
    }
    // #endregion widgets/dashboards/responsive-spans
}
