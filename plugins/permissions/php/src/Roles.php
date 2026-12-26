<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Query\Builder as Query;
use Illuminate\Support\Facades\DB;
use Spatie\Permission\Models\Permission;
use Spatie\Permission\Models\Role;
use Spatie\Permission\PermissionRegistrar;
use Spatie\Permission\Support\Config;

/** The roles that the panel's request reaches: those of its guard, and with Spatie's teams its tenant's and the application's. */
final readonly class Roles
{
    public function __construct(private Container $container, private CurrentTenant $tenant) {}

    /** @return class-string<Role> */
    public static function model(): string
    {
        /** @var class-string<Role> */
        return Config::roleModel();
    }

    public static function keyOf(Model $record): string
    {
        $key = $record->getKey();

        return is_scalar($key) ? (string) $key : '';
    }

    public function guard(): string
    {
        return $this->plugin()->guard;
    }

    public function superAdmin(): string
    {
        return $this->plugin()->superAdmin;
    }

    /** @return Builder<Role> */
    public function query(): Builder
    {
        return $this->reached(self::model()::query());
    }

    /**
     * @template TQuery of Builder<Role>|Query
     *
     * @param  TQuery  $query
     * @return TQuery
     */
    public function reached(Builder|Query $query): Builder|Query
    {
        $query->where('guard_name', $this->guard());
        if (Config::teamsEnabled()) {
            $query->where(fn (Builder|Query $of): Builder|Query => $of->whereNull(Config::teamForeignKey())->orWhere(Config::teamForeignKey(), getPermissionsTeamId()));
        }

        return $query;
    }

    /**
     * Those of the user in the panel, as the tables have them, whatever the model has loaded.
     *
     * @return BelongsToMany<Role, Model>
     */
    public function of(Model $user): BelongsToMany
    {
        /** @var BelongsToMany<Role, Model> $roles */
        $roles = $user->withoutRelations()->roles(); // @phpstan-ignore method.notFound (Of HasRoles, which the plugin checks at boot.)

        return $roles->where(Config::rolesTable().'.guard_name', $this->guard());
    }

    /**
     * What Spatie gave the user without a role.
     *
     * @return BelongsToMany<Permission, Model>
     */
    public function directlyOf(Model $user): BelongsToMany
    {
        /** @var BelongsToMany<Permission, Model> $permissions */
        $permissions = $user->withoutRelations()->permissions(); // @phpstan-ignore method.notFound (Of HasRoles too.)

        return $permissions->where(Config::permissionsTable().'.guard_name', $this->guard());
    }

    /** Who holds which role in the panel, under the request's tenant. */
    public function holders(): Query
    {
        $holders = DB::connection((new (self::model()))->getConnectionName())->table(Config::modelHasRolesTable())
            ->where('model_type', (new ($this->plugin()->userModel ?? self::model()))->getMorphClass());

        return Config::teamsEnabled() ? $holders->where(Config::teamForeignKey(), getPermissionsTeamId()) : $holders;
    }

    /** A tenant's role of the same name grants nothing more. */
    public function isSuperAdmin(Role $role): bool
    {
        return $role->name === $this->superAdmin() && $role->guard_name === $this->guard() && self::teamOf($role) === null;
    }

    /** Whether the role is the whole application's, which a tenant's own editors don't change. */
    public function isShared(Role $role): bool
    {
        return $this->tenant->get() !== null && self::teamOf($role) === null;
    }

    /**
     * Spatie drops its cache at each write, and another request may fill it again before the write commits, or this one
     * before it fails.
     */
    public static function forgetCache(): void
    {
        $forget = fn (): bool => app(PermissionRegistrar::class)->forgetCachedPermissions();
        $connection = (new (self::model()))->getConnection();
        $connection->afterCommit($forget);
        $connection->afterRollBack($forget);
    }

    private static function teamOf(Role $role): mixed
    {
        return Config::teamsEnabled() ? $role->getAttribute(Config::teamForeignKey()) : null;
    }

    /** The one of the panel that runs. */
    private function plugin(): Permissions
    {
        return $this->container->make(Permissions::class);
    }
}
