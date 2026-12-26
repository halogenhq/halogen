<?php

declare(strict_types=1);

namespace Halogen\Backup\Tests;

use Halogen\Backup\BackupServiceProvider;
use Halogen\HalogenServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;
use Laravel\Sanctum\SanctumServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;
use Spatie\Backup\BackupServiceProvider as LaravelBackupServiceProvider;
use Spatie\Backup\Tasks\Monitor\HealthChecks\MaximumAgeInDays;
use Spatie\Backup\Tasks\Monitor\HealthChecks\MaximumStorageInMegabytes;
use Spatie\SignalAwareCommand\SignalAwareCommandServiceProvider;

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
            SanctumServiceProvider::class,
            McpServiceProvider::class,
            SignalAwareCommandServiceProvider::class,
            LaravelBackupServiceProvider::class,
            BackupServiceProvider::class,
            AdminPanelProvider::class,
        ];
    }

    protected function defineDatabaseMigrations(): void
    {
        foreach (['migrations', 'ai'] as $directory) {
            $this->loadMigrationsFrom(__DIR__."/../../../vendor/halogen/halogen/database/{$directory}");
        }
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('cache.default', 'array');
        $config->set('queue.default', 'database');
        $config->set('queue.connections.database.retry_after', 7 * 3600);
        $config->set('queue.batching.database', $config->get('database.default'));
        $config->set('queue.failed.database', $config->get('database.default'));

        $config->set('backup.backup.name', 'shop');
        $config->set('backup.backup.password', 'zip_pass_19');
        $config->set('backup.backup.source.files.include', [__DIR__.'/files']);
        $config->set('backup.backup.source.databases', []);
        $config->set('backup.backup.destination.disks', ['vault_eu']);
        $config->set('backup.backup.temporary_directory', sys_get_temp_dir().'/halogen-backup-'.getmypid());
        $config->set('backup.notifications.notifications', array_map(fn (): array => [], $config->array('backup.notifications.notifications')));
        $config->set('backup.monitor_backups', [[
            'name' => 'shop',
            'disks' => ['vault_eu', 'vault_us'],
            'health_checks' => [MaximumAgeInDays::class => 1, MaximumStorageInMegabytes::class => 5000],
        ]]);
    }
}
