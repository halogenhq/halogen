<?php

declare(strict_types=1);

namespace Docs\Production\OwnDomain;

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
            // #region production/deployment/domain
            ->domain('admin.shop.example.com')
            ->path('/');
        // #endregion production/deployment/domain
    }
}
