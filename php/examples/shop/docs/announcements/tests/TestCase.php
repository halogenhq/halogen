<?php

namespace Acme\Announcements\Tests;

// #region test-and-deploy/test-extensions/3
use Acme\Announcements\AnnouncementsServiceProvider;
use Halogen\HalogenServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Orchestra\Testbench\TestCase as Testbench;

abstract class TestCase extends Testbench
{
    use InteractsWithPanels, RefreshDatabase;

    /** @return list<class-string<ServiceProvider>> */
    protected function getPackageProviders($app): array
    {
        return [
            InertiaServiceProvider::class,
            HalogenServiceProvider::class,
            AnnouncementsServiceProvider::class,
            AdminPanelProvider::class,
        ];
    }
}
// #endregion test-and-deploy/test-extensions/3
