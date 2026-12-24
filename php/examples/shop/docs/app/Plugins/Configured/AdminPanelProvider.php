<?php

declare(strict_types=1);

namespace Docs\Plugins\Configured;

// #region extending/plugins/install-2
use App\Admin\Plugins\StockAlerts;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\RenderHook;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region extending/build-a-plugin/4
            ->plugins([StockAlerts::make()->renderHook(RenderHook::SidebarNavStart)]);
        // #endregion extending/build-a-plugin/4
    }
}
// #endregion extending/plugins/install-2
