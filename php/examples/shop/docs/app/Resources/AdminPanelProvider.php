<?php

declare(strict_types=1);

namespace Docs\Resources;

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
            // #region resources/index/create-a-resource-4
            ->resources([CustomerResource::class]);
        // #endregion resources/index/create-a-resource-4
    }
}
