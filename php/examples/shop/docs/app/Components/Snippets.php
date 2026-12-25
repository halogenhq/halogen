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
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/custom-components/7
            ->assetModules([
                AssetModule::make('/build/halogen-extensions/extensions.js')->components(['StockStepper']),
            ]);
        // #endregion extending/custom-components/7
    }

    public static function elements(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/custom-elements/5
            ->assetModules([
                AssetModule::make('/halogen/elements.js')->components(['StockStepper']),
            ]);
        // #endregion extending/custom-elements/5
    }

    public static function both(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/asset-modules/1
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
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/asset-modules/stylesheet
            ->stylesheet('/css/print.css');
        // #endregion extending/asset-modules/stylesheet
    }
}
