<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;
use Spatie\Permission\Models\Permission;
use Spatie\Permission\Models\Role;
use Spatie\Permission\Support\Config;
use Spatie\Permission\Traits\HasRoles;

/**
 * What a user holds, read from the tables, since Spatie's cache may lag behind another request's write. A request reads it
 * once, and a write again in its transaction.
 */
#[Scoped]
final class Grants
{
    /** @var array<string, Held> */
    private array $held = [];

    /** @var array<string, list<string>> */
    private array $beyond = [];

    public function __construct(private readonly Roles $roles) {}

    public function of(?Authenticatable $user): Held
    {
        if (! $user instanceof Model || ! in_array(HasRoles::class, class_uses_recursive($user), true)) {
            return new Held;
        }

        return self::isWriting($user) ? $this->read($user) : $this->held[$this->keyOf($user)] ??= $this->read($user);
    }

    /** Whether the user holds each ability of the role, as giving, taking and deleting it needs. */
    public function covers(?Authenticatable $user, Role $role): bool
    {
        $held = $this->of($user);
        if ($held->isSuperAdmin) {
            return true;
        }
        if (! $user instanceof Model || $this->roles->isSuperAdmin($role)) {
            return false;
        }
        $beyond = self::isWriting($user) ? $this->beyond($held) : $this->beyond[$this->keyOf($user)] ??= $this->beyond($held);

        return ! in_array(Roles::keyOf($role), $beyond, true);
    }

    private function read(Model $user): Held
    {
        $roles = $this->roles->of($user)->get();
        if ($roles->contains($this->roles->isSuperAdmin(...))) {
            return new Held(isSuperAdmin: true);
        }
        /** @var class-string<Permission> $model */
        $model = Config::permissionModel();
        $key = (new $model)->getKeyName();
        $granted = $roles->isEmpty() ? new Collection : $model::query()->where('guard_name', $this->roles->guard())
            ->whereHas('roles', fn (Builder $of): Builder => $of->whereKey($roles->modelKeys()))->pluck($key, 'name');

        /** @var array<string, mixed> $permissions */
        $permissions = $this->roles->directlyOf($user)->pluck(Config::permissionsTable().".{$key}", 'name')->union($granted)->all();

        return new Held(permissions: $permissions);
    }

    /** @return list<string> The keys of the roles that hold an ability which the user lacks. */
    private function beyond(Held $held): array
    {
        return array_values($this->roles->query()
            ->whereHas('permissions', fn (Builder $of): Builder => $of->whereKeyNot(array_values($held->permissions)))
            ->get()->map(Roles::keyOf(...))->all());
    }

    private static function isWriting(Model $user): bool
    {
        return $user->getConnection()->transactionLevel() > 0;
    }

    private function keyOf(Model $user): string
    {
        return json_encode([$this->roles->guard(), $this->roles->superAdmin(), $user::class, $user->getKey(), getPermissionsTeamId()], JSON_THROW_ON_ERROR);
    }
}
