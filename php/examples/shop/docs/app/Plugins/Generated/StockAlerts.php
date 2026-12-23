<?php

declare(strict_types=1);

namespace Docs\Plugins\Generated;

// #region extending/build-a-plugin/2
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\RenderHook;

/** The Stock Alerts plugin. Its setters hold what an application decides for one panel. */
class StockAlerts implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    // The version that the module's files were built for too.
    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel
            ->renderHooks([HookComponent::make(RenderHook::SidebarNavEnd, 'StockAlertsNotice')])
            ->assetModules([
                AssetModule::embedded('stock-alerts', resource_path('halogen/stock-alerts'), 'stock-alerts.js')
                    ->schema(1)
                    ->components(['StockAlertsNotice']),
            ]);
    }
}
// #endregion extending/build-a-plugin/2
