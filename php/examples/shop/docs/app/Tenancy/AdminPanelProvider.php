<?php

declare(strict_types=1);

namespace Docs\Tenancy;

use App\Models\Store;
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
            // #region users-and-access/tenancy/set-up-2
            ->tenant(Store::class);
        // #endregion users-and-access/tenancy/set-up-2
    }
}
