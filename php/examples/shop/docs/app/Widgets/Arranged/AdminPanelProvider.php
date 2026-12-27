<?php

declare(strict_types=1);

namespace Docs\Widgets\Arranged;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region widgets/dashboards/layouts
            ->pages([ShopDashboard::class])
            ->dashboardLayouts();
        // #endregion widgets/dashboards/layouts
    }
}
