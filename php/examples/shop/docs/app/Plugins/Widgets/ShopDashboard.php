<?php

declare(strict_types=1);

namespace Docs\Plugins\Widgets;

// #region extending/build-a-plugin/reference-10
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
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

    public function widgets(): array
    {
        return [ShopOverview::make()->eager(), RevenuePerWeek::class, OrdersByStatus::class];
    }

    public function withoutPanelWidgets(): array
    {
        return [OutOfStock::class];
    }
}
// #endregion extending/build-a-plugin/reference-10
