<?php

declare(strict_types=1);

namespace Docs\Plugins\Services\Package;

// #region extending/build-a-plugin/reference-5
use Illuminate\Support\ServiceProvider;

final class MaintenanceBannerServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(__DIR__.'/../config/maintenance-banner.php', 'maintenance-banner');
    }

    public function boot(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/../database/migrations');
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
    }
}
// #endregion extending/build-a-plugin/reference-5
