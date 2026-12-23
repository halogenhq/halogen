<?php

declare(strict_types=1);

namespace App\Models;

use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Attributes\RouteKey;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

#[RouteKey('slug')]
final class Publication extends Model implements Tenant
{
    public function tenantName(): string
    {
        return $this->name;
    }

    /** @return BelongsToMany<User, $this> */
    public function users(): BelongsToMany
    {
        return $this->belongsToMany(User::class);
    }
}
