<?php

declare(strict_types=1);

namespace Docs\Plugins\Targets;

// #region extending/asset-modules/5
use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\Plugin;

final class StockAlerts implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $files = resource_path('halogen/stock-alerts');

        $panel->assetModules([
            AssetModule::embedded('stock-alerts', $files, 'react/stock-alerts.js')
                ->renderer('react')
                ->schema(1)
                ->components(['StockAlertsNotice']),
            AssetModule::embedded('stock-alerts', $files, 'stock-alerts.js')
                ->schema(1)
                ->components(['StockAlertsNotice'])
                ->stylesheets(['stock-alerts.css']),
        ]);
    }
}
// #endregion extending/asset-modules/5
