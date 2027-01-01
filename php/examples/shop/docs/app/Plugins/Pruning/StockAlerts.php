<?php

declare(strict_types=1);

namespace Docs\Plugins\Pruning;

// #region extending/build-a-plugin/on-prune
use Halogen\Panel;
use Halogen\Plugin;
use Illuminate\Support\Facades\DB;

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
        $panel->onPrune('stock alert emails', fn (): int => DB::table('stock_alert_emails')
            ->where('sent_at', '<', now()->subDays(30))
            ->delete());
    }
}
// #endregion extending/build-a-plugin/on-prune
