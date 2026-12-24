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
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region users-and-access/login/1
            ->loginRateLimit(10);
        // #endregion users-and-access/login/1
    }
}
