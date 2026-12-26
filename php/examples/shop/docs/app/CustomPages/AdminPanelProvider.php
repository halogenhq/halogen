<?php

declare(strict_types=1);

namespace Docs\CustomPages;

use Docs\CustomPages\Scan\ScanToShipPage;
use Halogen\AssetModule;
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
            // #region panels/pages/asset-module
            ->pages([ScanToShipPage::class])
            ->assetModules([
                AssetModule::make('/build/halogen-extensions/extensions.js')->pages(['ScanToShip']),
            ]);
        // #endregion panels/pages/asset-module
    }
}
