<?php

declare(strict_types=1);

namespace Docs\Production\ServerRendering;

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
            // #region test-and-deploy/performance/server-rendering-panel
            ->ssr();
        // #endregion test-and-deploy/performance/server-rendering-panel
    }
}
