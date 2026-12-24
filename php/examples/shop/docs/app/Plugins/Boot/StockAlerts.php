<?php

declare(strict_types=1);

namespace Docs\Plugins\Boot;

// #region extending/build-a-plugin/reference-12
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use LogicException;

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
        $panel->onBoot(function (PanelInfo $panel): void {
            if ($panel->tenant !== null) {
                throw new LogicException("The panel [{$panel->id}] has tenants, and Stock alerts counts the products of every store.");
            }
            if (config()->integer('stock-alerts.threshold') < 1) {
                throw new LogicException('STOCK_ALERTS_THRESHOLD must be at least 1.');
            }
        });
    }
}
// #endregion extending/build-a-plugin/reference-12
