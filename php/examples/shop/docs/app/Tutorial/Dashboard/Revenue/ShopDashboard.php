<?php

declare(strict_types=1);

namespace Docs\Tutorial\Dashboard\Revenue;

// #region getting-started/tutorial-actions/dashboard-4
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Halogen\Dashboard;

class ShopDashboard extends Dashboard
{
    // The panel's home.
    public function slug(): string
    {
        return '';
    }

    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [
            ShopOverview::make()->eager(),
            RevenuePerWeek::class,
        ];
    }
}
// #endregion getting-started/tutorial-actions/dashboard-4
