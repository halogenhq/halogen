<?php

declare(strict_types=1);

namespace Docs\Plugins\Configured;

// #region extending/plugins/install-2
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
            ->plugins([StockAlerts::make()->columnSpan(1)]);
    }
}
// #endregion extending/plugins/install-2
