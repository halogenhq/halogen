<?php

declare(strict_types=1);

namespace App\Plugins;

use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;
use InvalidArgumentException;

final class StockAlertsServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(__DIR__.'/config/stock-alerts.php', 'stock-alerts');
    }

    public function boot(): void
    {
        if (config()->integer('stock-alerts.threshold') < 1) {
            throw new InvalidArgumentException('STOCK_ALERTS_THRESHOLD is at least 1.');
        }
        Gate::define('view-stock-alerts', fn (User $user): bool => $user->isAdmin());
    }
}
