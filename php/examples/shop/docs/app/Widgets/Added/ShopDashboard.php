<?php

declare(strict_types=1);

namespace Docs\Widgets\Added;

use App\Admin\Widgets\ShopOverview;
use Docs\Widgets\HomeDashboard;
use Docs\Widgets\OnResources\StockLevels;

final class ShopDashboard extends HomeDashboard
{
    // #region widgets/dashboards/without-panel-widget
    public function widgets(): array
    {
        return [ShopOverview::class];
    }

    public function withoutPanelWidgets(): array
    {
        return [StockLevels::class];
    }
    // #endregion widgets/dashboards/without-panel-widget
}
