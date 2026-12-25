<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Permissions\Permissions;
use Halogen\Permissions\PermissionsServiceProvider;
use Halogen\Permissions\TenantTeamResolver;
use Halogen\React\React;
use Illuminate\Foundation\Auth\User;
use Inertia\ServiceProvider as InertiaServiceProvider;
use LogicException;
use Orchestra\Testbench\TestCase as Testbench;
use PHPUnit\Framework\Attributes\DataProvider;
use Spatie\Permission\PermissionRegistrar;
use Spatie\Permission\PermissionServiceProvider;

/** What would share roles that belong apart, or grant more than a name says, stops the application as it starts. */
final class BootTest extends Testbench
{
    protected function getPackageProviders($app): array
    {
        return [InertiaServiceProvider::class, HalogenServiceProvider::class, PermissionServiceProvider::class, PermissionsServiceProvider::class];
    }

    /** @return array<string, array{array<string, mixed>, bool, string, string|null}> */
    public static function settings(): array
    {
        $teams = ['permission.teams' => true, 'permission.team_resolver' => TenantTeamResolver::class];

        return [
            'a panel' => [[], false, 'super-admin', null],
            'a panel with tenants' => [$teams, true, 'super-admin', null],
            'no name' => [[], false, ' ', 'superAdmin() names no role'],
            'a user without roles' => [['auth.providers.users.model' => User::class], false, 'super-admin', 'takes no roles'],
            'wildcards' => [['permission.enable_wildcard_permission' => true], false, 'super-admin', 'wildcards are on'],
            'tenants without teams' => [[], true, 'super-admin', "Spatie's teams are off"],
            'tenants under another resolver' => [['permission.teams' => true], true, 'super-admin', 'Set team_resolver'],
            'teams without tenants' => [$teams, false, 'super-admin', 'the panel has no tenants'],
        ];
    }

    /** @param array<string, mixed> $config */
    #[DataProvider('settings')]
    public function test_the_boot_refuses(array $config, bool $hasTenants, string $superAdmin, ?string $problem): void
    {
        config(['auth.providers.users.model' => Member::class, ...$config]);
        // It read the teams as Spatie's provider booted.
        app()->forgetInstance(PermissionRegistrar::class);
        $panel = Panel::make('admin')->renderer(React::class)->accessFor('open-admin')->plugins([Permissions::make()->superAdmin($superAdmin)]);
        $provider = new class(app(), $hasTenants ? $panel->tenant(Publication::class) : $panel) extends PanelProvider
        {
            public function __construct(mixed $app, private readonly Panel $panel)
            {
                parent::__construct($app);
            }

            public function panel(): Panel
            {
                return $this->panel;
            }
        };
        if ($problem !== null) {
            $this->expectException(LogicException::class);
            $this->expectExceptionMessage($problem);
        }

        app()->register($provider);
        $this->assertNull($problem);
    }
}
