<?php

declare(strict_types=1);

namespace Docs\Actions;

use Halogen\Navigation\MenuItem;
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
            ->pages([Stock::class])
            // #region actions/placing-actions/5
            ->userMenuItems([MenuItem::action(ChangeMyName::class)]);
        // #endregion actions/placing-actions/5
    }
}
