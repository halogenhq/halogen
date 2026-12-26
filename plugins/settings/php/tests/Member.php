<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Halogen\Tenancy\HasTenants;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Auth\User;
use Illuminate\Support\Collection;

/**
 * A Reader sees no settings, a Viewer sees them and a Manager saves them.
 *
 * @property string $name
 *
 * @implements HasTenants<Store>
 */
final class Member extends User implements HasTenants
{
    protected $table = 'users';

    protected $guarded = [];

    public static function named(string $name): self
    {
        return self::query()->firstOrCreate(['email' => strtolower($name).'@example.com'], ['name' => $name, 'password' => 'secret']);
    }

    /** @return Collection<int, Store> */
    public function panelTenants(): Collection
    {
        return Store::query()->get();
    }

    public function canAccessTenant(Model $tenant): bool
    {
        return true;
    }
}
