<?php

declare(strict_types=1);

namespace Docs\Users;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            // #region users-and-access/index/panel-access-2
            ->accessFor('open-admin');
        // #endregion users-and-access/index/panel-access-2
    }
}
