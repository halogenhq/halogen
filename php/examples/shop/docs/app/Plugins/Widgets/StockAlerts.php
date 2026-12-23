<?php

declare(strict_types=1);

namespace Docs\Plugins\Widgets;

// #region extending/build-a-plugin/reference-9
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
        $panel->widgets([OutOfStock::class]);
    }
}
// #endregion extending/build-a-plugin/reference-9
