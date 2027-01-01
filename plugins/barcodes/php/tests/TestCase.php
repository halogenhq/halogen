<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Halogen\Barcodes\BarcodesServiceProvider;
use Halogen\HalogenServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;

#[WithMigration('laravel', 'notifications')]
abstract class TestCase extends Testbench
{
    use InteractsWithPanels, RefreshDatabase;

    /**
     * @param  Application  $app
     * @return list<class-string<ServiceProvider>>
     */
    protected function getPackageProviders($app): array
    {
        return [InertiaServiceProvider::class, HalogenServiceProvider::class, BarcodesServiceProvider::class, AdminPanelProvider::class, CameraPanelProvider::class];
    }

    protected function defineDatabaseMigrations(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/../../../vendor/halogen/halogen/database/migrations');
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('cache.default', 'array');
    }
}
