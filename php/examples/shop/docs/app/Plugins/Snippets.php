<?php

declare(strict_types=1);

namespace Docs\Plugins;

use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\React\React;
use Illuminate\Routing\Router;

final class Snippets
{
    public static function module(): AssetModule
    {
        // #region extending/asset-modules/2
        return AssetModule::embedded('stock-alerts', resource_path('halogen/stock-alerts'), 'stock-alerts.js')
            ->schema(1)
            ->components(['StockAlertsNotice'])
            ->stylesheets(['stock-alerts.css']);
        // #endregion extending/asset-modules/2
    }

    public static function publicRoute(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/build-a-plugin/reference-14
            ->routes(fn (Router $router) => $router->get('stock-alerts/status', fn (): string => 'ok'));
        // #endregion extending/build-a-plugin/reference-14
    }
}
