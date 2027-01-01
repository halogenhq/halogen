<?php

declare(strict_types=1);

namespace Halogen\EmailTexts\Tests;

use Halogen\Tenancy\HasTenants;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Auth\User;
use Illuminate\Support\Collection;

/**
 * Ada changes the texts, Bao reads them, and Chi does neither.
 *
 * @property string $name
 *
 * @implements HasTenants<Team>
 */
final class Member extends User implements HasTenants
{
    protected $table = 'users';

    protected $guarded = [];

    public static function named(string $name): self
    {
        return self::query()->firstOrCreate(['email' => strtolower($name).'@example.com'], ['name' => $name, 'password' => 'secret']);
    }

    /** @return Collection<int, Team> */
    public function panelTenants(): Collection
    {
        return Team::query()->get();
    }

    public function canAccessTenant(Model $tenant): bool
    {
        return true;
    }
}
