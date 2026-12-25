<?php

declare(strict_types=1);

namespace Docs\Production\Replicas;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Foundation\Http\Middleware\PreventStaleDatabaseReads;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region production/deployment/replicas
            ->middleware([PreventStaleDatabaseReads::for(10)]);
        // #endregion production/deployment/replicas
    }
}
