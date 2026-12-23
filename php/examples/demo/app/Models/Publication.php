<?php

declare(strict_types=1);

namespace App\Models;

use Halogen\Tenancy\HasTenantAvatar;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Attributes\RouteKey;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Support\Facades\Storage;

#[RouteKey('slug')]
final class Publication extends Model implements HasTenantAvatar, Tenant
{
    public function tenantName(): string
    {
        return $this->name;
    }

    public function tenantAvatarUrl(): ?string
    {
        return $this->logo === null ? null : Storage::disk('public')->url($this->logo);
    }

    /** @return BelongsToMany<User, $this> */
    public function users(): BelongsToMany
    {
        return $this->belongsToMany(User::class);
    }
}
