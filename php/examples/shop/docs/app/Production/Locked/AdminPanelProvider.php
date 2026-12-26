<?php

declare(strict_types=1);

namespace Docs\Production\Locked;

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
            // #region production/deployment/session-lock
            ->sessionLock(30)
            ->sessionLockWait(5);
        // #endregion production/deployment/session-lock
    }
}
