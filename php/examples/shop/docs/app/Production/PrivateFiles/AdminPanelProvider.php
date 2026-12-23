<?php

declare(strict_types=1);

namespace Docs\Production\PrivateFiles;

// #region test-and-deploy/workers/files-3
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
            ->filesDisk('local');
    }
}
// #endregion test-and-deploy/workers/files-3
