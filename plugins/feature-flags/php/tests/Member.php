<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

use Halogen\Tenancy\HasTenants;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Foundation\Auth\User;
use Illuminate\Support\Collection;

/**
 * @property int $id
 * @property string $name
 * @property string $email
 *
 * @implements HasTenants<Team>
 */
final class Member extends User implements HasTenants
{
    protected $table = 'users';

    protected $guarded = [];

    /** Whom the application lets see the flags and change them. */
    public static function staff(string $name = 'Grace Hopper'): self
    {
        return self::named($name, 'forge.example');
    }

    public static function named(string $name, string $domain = 'reader.example', ?Team $team = null): self
    {
        return self::query()->create(['name' => $name, 'email' => strtolower(explode(' ', $name)[0])."@{$domain}", 'password' => 'secret', 'team_id' => $team?->id]);
    }

    /** @return BelongsTo<Team, $this> */
    public function team(): BelongsTo
    {
        return $this->belongsTo(Team::class);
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
