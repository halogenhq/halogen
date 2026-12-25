<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Settings\SettingsServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;
use Laravel\Sanctum\SanctumServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;
use Spatie\LaravelSettings\LaravelSettingsServiceProvider;

#[WithMigration]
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
            SanctumServiceProvider::class,
            McpServiceProvider::class,
            LaravelSettingsServiceProvider::class,
            SettingsServiceProvider::class,
            AdminPanelProvider::class,
            StorePanelProvider::class,
        ];
    }

    protected function defineDatabaseMigrations(): void
    {
        foreach ([__DIR__.'/migrations', __DIR__.'/../../../vendor/halogen/halogen/database/migrations', __DIR__.'/../../../vendor/halogen/halogen/database/ai'] as $path) {
            $this->loadMigrationsFrom($path);
        }
    }

    /**
     * laravel-settings binds the classes as its provider registers.
     *
     * @param  Application  $app
     */
    protected function resolveApplicationConfiguration($app): void
    {
        parent::resolveApplicationConfiguration($app);
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('cache.default', 'array');
        $config->set('settings.settings', [PaymentSettings::class, StoreSettings::class]);
        $config->set('settings.auto_discover_settings', []);
        $config->set('settings.migrations_paths', [__DIR__.'/settings']);
        $config->set('settings.cache.enabled', true);
    }
}
