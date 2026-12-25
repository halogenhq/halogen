<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Permissions\PermissionsServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;
use Laravel\Sanctum\SanctumServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;
use Spatie\Permission\Models\Permission;
use Spatie\Permission\Models\Role;
use Spatie\Permission\PermissionServiceProvider;

#[WithMigration('laravel')]
abstract class TestCase extends Testbench
{
    use InteractsWithPanels, RefreshDatabase;

    /** @var class-string<ServiceProvider> */
    protected const string PANEL = AdminPanelProvider::class;

    /** What an editor of the staff holds. */
    protected const array EDITOR = [
        'Gate::open_admin', 'MemberPolicy::view_any', 'MemberPolicy::view', 'MemberPolicy::update',
        'RolePolicy::view_any', 'RolePolicy::view', 'RolePolicy::create', 'RolePolicy::update', 'RolePolicy::delete', 'PostPolicy::view_any',
    ];

    protected const array WRITER = ['Gate::open_admin', 'PostPolicy::view_any', 'PostPolicy::view', 'PostPolicy::update', 'PostPolicy::delete'];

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
            PermissionServiceProvider::class,
            PermissionsServiceProvider::class,
            static::PANEL,
        ];
    }

    protected function defineDatabaseMigrations(): void
    {
        foreach (['migrations', 'ai'] as $directory) {
            $this->loadMigrationsFrom(__DIR__."/../../../vendor/halogen/halogen/database/{$directory}");
        }
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('cache.default', 'array');
    }

    /** @param list<string> $abilities */
    protected function role(string $name, array $abilities): Role
    {
        $role = Role::query()->create(['name' => $name]);
        $role->givePermissionTo(array_map(fn (string $ability): string => Permission::findOrCreate($ability)->name, $abilities));

        return $role;
    }
}
