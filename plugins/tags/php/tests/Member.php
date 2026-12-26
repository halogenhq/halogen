<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

use Halogen\Tenancy\HasTenants;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Auth\User;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Collection;

/**
 * Ada names new topics and keeps their list, and Bao chooses among the topics that exist. So does Cleo, whose role lacks new
 * topics, though the policy allows her.
 *
 * @property int $id
 * @property string $name
 *
 * @implements HasTenants<Publication>
 */
final class Member extends User implements HasTenants
{
    use Notifiable;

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
