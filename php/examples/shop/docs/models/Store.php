<?php

declare(strict_types=1);

namespace App\Models;

// #region users-and-access/tenancy/set-up-1
use Halogen\Tenancy\HasTenantAvatar;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Foundation\Auth\User;

/**
 * @property int $id
 * @property string $name
 * @property string $slug
 * @property string|null $logo
 */
final class Store extends Model implements HasTenantAvatar, Tenant
{
    public function getRouteKeyName(): string
    {
        return 'slug';
    }

    public function tenantName(): string
    {
        return $this->name;
    }

    public function tenantAvatarUrl(): ?string
    {
        return $this->logo;
    }

    /** @return BelongsToMany<User, $this> */
    public function users(): BelongsToMany
    {
        return $this->belongsToMany(User::class);
    }
}
// #endregion users-and-access/tenancy/set-up-1
