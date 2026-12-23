<?php

declare(strict_types=1);

namespace Docs\Users\Login;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        // #region users-and-access/login/1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->loginRateLimit(10);
        // #endregion users-and-access/login/1
    }
}
