<?php

declare(strict_types=1);

namespace Docs\Tutorial\SetUp;

// #region getting-started/tutorial/set-up-13
use App\Admin\Dashboards\ShopDashboard;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->brandName('Shop')
            ->brandLogo('/logo.svg')
            ->darkModeBrandLogo('/logo-dark.svg')
            ->brandLogoHeight('1.75rem')
            ->favicon('/favicon.svg')
            ->pages([ShopDashboard::class]);
    }
}
// #endregion getting-started/tutorial/set-up-13
