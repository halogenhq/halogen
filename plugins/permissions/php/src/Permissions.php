<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Authorization\PolicyAbility;
use Halogen\Cluster;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use LogicException;
use Spatie\Permission\Models\Permission;
use Spatie\Permission\Models\Role;
use Spatie\Permission\Support\Config;
use Spatie\Permission\Traits\HasRoles;

/**
 * Spatie's roles grant the abilities that a panel checks. The panel denies a user what none of their roles holds, and its
 * policies decide the rest. The super-admin role holds every ability. The application gives the first one, from a seeder.
 */
final class Permissions implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    public private(set) string $superAdmin = 'super-admin';

    /** The panel's, which its roles are kept under. */
    public private(set) string $guard = '';

    /** @var class-string<Model>|null The panel's users. */
    public private(set) ?string $userModel = null;

    private bool $hasTenants = false;

    public static function make(): self
    {
        return new self;
    }

    /** Names the role whose holders hold every ability. Only they give and change it, and nobody renames or deletes it. */
    public function superAdmin(string $role): self
    {
        $this->superAdmin = $role;

        return $this;
    }

    /** @param class-string<Cluster> $cluster Holds the Roles page. */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    public function id(): string
    {
        return 'permissions';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel
            ->resources([RoleResource::class])
            ->authorizeUsing($this->answer(...))
            ->resourcesUsing($this->addToUsers(...))
            ->onBoot($this->boot(...));
    }

    private function answer(Authenticatable $user, PolicyAbility $ability): ?bool
    {
        // Each role is given under a tenant, so before the panel knows it, as for its access, the policy decides alone.
        if ($this->hasTenants && app(CurrentTenant::class)->get() === null) {
            return null;
        }

        return app(Grants::class)->of($user)->has($ability->name) ? null : false;
    }

    /** @param \Halogen\Resource<*> $resource */
    private function addToUsers(Resource $resource, ResourceAdditions $additions): void
    {
        if ($this->userModel !== null && is_a($resource->model(), $this->userModel, true)) {
            $assignments = app(Assignments::class);
            $additions
                ->addColumns([$assignments->column()])
                ->addFilters([$assignments->filter()])
                ->addRecordActions([AssignRoles::class])
                ->addBulkActions([AssignRolesInBulk::class]);
        }
    }

    private function boot(PanelInfo $panel): void
    {
        $provider = config("auth.guards.{$panel->guard}.provider");
        $model = is_string($provider) ? config("auth.providers.{$provider}.model") : null;
        $isKept = is_string($model) && is_a($model, Model::class, true);
        $hasTeams = Config::teamsEnabled();
        $problem = match (true) {
            trim($this->superAdmin) === '' => 'superAdmin() names no role. Name the one whose holders hold every ability, such as `super-admin`.',
            ! $isKept => "the guard [{$panel->guard}] has no Eloquent model of its users, which Spatie's roles need.",
            ! in_array(HasRoles::class, class_uses_recursive($model), true) => "{$model} takes no roles. Add Spatie's HasRoles trait to it.",
            ! is_a(Config::roleModel(), Role::class, true) => 'permission.models.role has to extend '.Role::class.'.',
            ! is_a(Config::permissionModel(), Permission::class, true) => 'permission.models.permission has to extend '.Permission::class.'.',
            Config::wildcardPermissionsEnabled() => "wildcards are on, so that one of Spatie's grants could cover several of the panel's abilities. Turn enable_wildcard_permission off in config/permission.php.",
            $panel->tenant === null && $hasTeams => "Spatie's teams are on, and the panel has no tenants to give its roles under. Turn teams off in config/permission.php, or give the panel its tenant().",
            $panel->tenant !== null && ! $hasTeams => "the panel has tenants, and Spatie's teams are off, which would give each user their roles in every tenant. Set teams to true in config/permission.php before its tables are migrated.",
            $panel->tenant !== null && ! is_a((string) config()->string('permission.team_resolver', ''), TenantTeamResolver::class, true) => "the panel has tenants, which Spatie's teams have to follow. Set team_resolver to ".TenantTeamResolver::class.'::class in config/permission.php.',
            default => null,
        };
        if ($problem !== null) {
            throw new LogicException("The [permissions] plugin of the [{$panel->id}] panel: {$problem}");
        }
        /** @var class-string<Model> $model */
        $this->userModel = $model;
        $this->guard = $panel->guard;
        $this->hasTenants = $panel->tenant !== null;
    }
}
