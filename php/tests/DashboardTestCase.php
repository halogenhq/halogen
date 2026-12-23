<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Dashboards\DashboardPanelProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Inertia\ServiceProvider;

/** A panel with a home, a dashboard that keeps its filters, and one of its reports. */
abstract class DashboardTestCase extends PanelTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['app.debug' => true]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, DashboardPanelProvider::class];
    }
}
