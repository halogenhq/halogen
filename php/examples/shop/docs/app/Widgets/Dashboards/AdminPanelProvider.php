<?php

declare(strict_types=1);

namespace Docs\Widgets\Dashboards;

use App\Admin\Dashboards\ShopDashboard;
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
            // #region widgets/dashboards/register
            ->pages([ShopDashboard::class, ReportsDashboard::class]);
        // #endregion widgets/dashboards/register
    }
}
