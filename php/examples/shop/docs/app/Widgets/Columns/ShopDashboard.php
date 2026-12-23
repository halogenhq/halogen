<?php

declare(strict_types=1);

namespace Docs\Widgets\Columns;

// #region widgets/dashboards/2
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use Halogen\Dashboard;

final class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'view-panel';
    }

    public function slug(): string
    {
        return '';
    }

    public function columns(): array
    {
        return ['default' => 1, 'lg' => 3];
    }

    public function widgets(): array
    {
        return [
            RevenuePerWeek::make()->columnSpan(2),
            OrdersByStatus::class,
        ];
    }
}
// #endregion widgets/dashboards/2
