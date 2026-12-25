<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

use Halogen\Tenancy\HasTenants;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Auth\User;
use Illuminate\Support\Collection;
use Spatie\Permission\Traits\HasRoles;

/**
 * Ada is the super admin, Bao edits the users and the roles, Cam writes, and Dan has no role.
 *
 * @property int $id
 * @property string $name
 *
 * @implements HasTenants<Publication>
 */
final class Member extends User implements HasTenants
{
    use HasRoles;

    protected $table = 'users';

    protected $guarded = [];

    protected $hidden = ['password', 'remember_token'];

    public static function named(string $name): self
    {
        return self::query()->firstOrCreate(['email' => strtolower($name).'@example.com'], ['name' => $name, 'password' => 'secret']);
    }

    /** @return Collection<int, Publication> */
    public function panelTenants(): Collection
    {
        return Publication::query()->get();
    }

    public function canAccessTenant(Model $tenant): bool
    {
        return true;
    }
}
