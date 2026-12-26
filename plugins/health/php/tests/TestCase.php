<?php

declare(strict_types=1);

namespace Halogen\Health\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Health\HealthServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Orchestra\Testbench\TestCase as Testbench;
use Spatie\Health\HealthServiceProvider as SpatieServiceProvider;

abstract class TestCase extends Testbench
{
    use InteractsWithPanels, RefreshDatabase;

    /**
     * @param  Application  $app
     * @return list<class-string<ServiceProvider>>
     */
    protected function getPackageProviders($app): array
    {
        return [
            InertiaServiceProvider::class,
            HalogenServiceProvider::class,
            SpatieServiceProvider::class,
            HealthServiceProvider::class,
            AdminPanelProvider::class,
        ];
    }

    // An application publishes laravel-health's migration, a stub with no date.
    protected function defineDatabaseMigrations(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $app->make('config')->set('health.notifications.enabled', false);
    }
}
