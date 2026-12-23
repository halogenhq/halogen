<?php

declare(strict_types=1);

namespace Docs\Tables\Views;

// #region tables/saved-views/3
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
            ->savedViews();
    }
}
// #endregion tables/saved-views/3
