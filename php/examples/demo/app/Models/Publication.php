<?php

declare(strict_types=1);

namespace App\Models;

use Halogen\Tenancy\HasCurrentTenantLabel;
use Halogen\Tenancy\HasTenantAvatar;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Attributes\RouteKey;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Support\Facades\Storage;

#[RouteKey('slug')]
final class Publication extends Model implements HasCurrentTenantLabel, HasTenantAvatar, Tenant
{
    public function tenantName(): string
    {
        return $this->name;
    }

    public function tenantAvatarUrl(): ?string
    {
        return $this->logo === null ? null : Storage::disk('public')->url($this->logo);
    }

    /** The panel's brand is the magazine's name too, so the line tells the title from the brand above it. */
    public function currentTenantLabel(): string
    {
        return __('Current publication');
    }

    /** @return BelongsToMany<User, $this> */
    public function users(): BelongsToMany
    {
        return $this->belongsToMany(User::class);
    }
}
