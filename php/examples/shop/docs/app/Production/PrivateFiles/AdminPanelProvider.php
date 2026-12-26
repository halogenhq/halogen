<?php

declare(strict_types=1);

namespace Docs\Production\PrivateFiles;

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
            // #region test-and-deploy/workers/files-3
            ->filesDisk('local');
        // #endregion test-and-deploy/workers/files-3
    }
}
