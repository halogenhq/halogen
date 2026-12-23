<?php

declare(strict_types=1);

namespace Docs\Testing;

// #region test-and-deploy/test-extensions/2
use App\Admin\Dashboards\ShopDashboard;
use App\Plugins\StockAlerts;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class SuppliersPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('suppliers')
            ->path('suppliers')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->pages([ShopDashboard::class])
            ->plugins([StockAlerts::make()->columnSpan(1)]);
    }
}
// #endregion test-and-deploy/test-extensions/2
