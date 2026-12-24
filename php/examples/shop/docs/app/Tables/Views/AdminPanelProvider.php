<?php

declare(strict_types=1);

namespace Docs\Tables\Views;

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
            // #region tables/saved-views/3
            ->savedViews();
        // #endregion tables/saved-views/3
    }
}
