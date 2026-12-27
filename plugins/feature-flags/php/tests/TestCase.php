<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

use Halogen\FeatureFlags\FeatureFlagsServiceProvider;
use Halogen\HalogenServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Laravel\Pennant\PennantServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;

#[WithMigration('laravel')]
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
            PennantServiceProvider::class,
            FeatureFlagsServiceProvider::class,
            AdminPanelProvider::class,
            DeskPanelProvider::class,
        ];
    }

    protected function defineDatabaseMigrations(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/../../../vendor/halogen/halogen/database/migrations');
        $this->loadMigrationsFrom(__DIR__.'/../../../vendor/laravel/pennant/database/migrations');
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $app->make('config')->set('auth.providers.users.model', Member::class);
        $app->make('config')->set('cache.default', 'array');
    }
}
