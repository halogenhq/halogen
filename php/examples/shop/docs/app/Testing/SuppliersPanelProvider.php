<?php

declare(strict_types=1);

namespace Docs\Testing;

// #region test-and-deploy/test-extensions/2
use App\Admin\Plugins\StockAlerts;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\RenderHook;

final class SuppliersPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('suppliers')
            ->path('suppliers')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->plugins([StockAlerts::make()->renderHook(RenderHook::SidebarNavStart)]);
    }
}
// #endregion test-and-deploy/test-extensions/2
