<?php

declare(strict_types=1);

namespace Acme\MaintenanceBanner;

// #region extending/publish-a-plugin/6
use Illuminate\Support\ServiceProvider;

final class MaintenanceBannerServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(__DIR__.'/../config/acme-halogen-maintenance-banner.php', 'acme-halogen-maintenance-banner');
    }
}
// #endregion extending/publish-a-plugin/6
