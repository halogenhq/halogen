<?php

declare(strict_types=1);

namespace Docs\Tutorial\Dashboard\Revenue;

// #region getting-started/tutorial-actions/dashboard-4
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

// The panel's home.
#[Slug('')]
class ShopDashboard extends Dashboard
{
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
