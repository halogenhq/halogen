<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Operations\OperationsServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;
use Spatie\ScheduleMonitor\ScheduleMonitorServiceProvider;

#[WithMigration('laravel', 'queue', 'notifications')]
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
            ScheduleMonitorServiceProvider::class,
            OperationsServiceProvider::class,
            AdminPanelProvider::class,
        ];
    }

    // An application publishes the monitor's migration, a stub with no date.
    protected function defineDatabaseMigrations(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('queue.default', 'database');
        $config->set('queue.batching.database', $config->get('database.default'));
        $config->set('queue.failed.database', $config->get('database.default'));
        // Nothing listens there.
        $config->set('database.redis.client', 'phpredis');
        $config->set('database.redis.default', ['host' => '127.0.0.1', 'port' => 1, 'max_retries' => 0]);
    }
}
