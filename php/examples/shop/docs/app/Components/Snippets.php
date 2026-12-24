<?php

declare(strict_types=1);

namespace Docs\Components;

use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\React\React;

final class Snippets
{
    public static function one(): Panel
    {
        // #region extending/custom-components/7
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->assetModules([
                AssetModule::make('/build/halogen-extensions/extensions.js')->components(['StockStepper']),
            ]);
        // #endregion extending/custom-components/7
    }

    public static function elements(): Panel
    {
        // #region extending/custom-elements/5
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->assetModules([
                AssetModule::make('/halogen/elements.js')->components(['StockStepper']),
            ]);
        // #endregion extending/custom-elements/5
    }

    public static function both(): Panel
    {
        // #region extending/asset-modules/1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->assetModules([
                AssetModule::make('/build/halogen-extensions/extensions.js')
                    ->components(['StockStepper', 'StockLevel', 'StockLevelEntry'])
                    ->pages(['Restock']),
                AssetModule::make('/halogen/elements.js')->components(['StockMap']),
            ]);
        // #endregion extending/asset-modules/1
    }

    public static function styled(): Panel
    {
        // #region extending/asset-modules/stylesheet
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->stylesheet('/css/print.css');
        // #endregion extending/asset-modules/stylesheet
    }
}
