<?php

declare(strict_types=1);

namespace Docs\Plugins\Added;

// #region extending/plugins/1
use App\Admin\Dashboards\ShopDashboard;
use App\Plugins\StockAlerts;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->pages([ShopDashboard::class])
            ->plugins([StockAlerts::make()]);
    }
}
// #endregion extending/plugins/1
