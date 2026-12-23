<?php

declare(strict_types=1);

namespace Docs\Tenancy;

// #region users-and-access/tenancy/set-up-1
use App\Enums\Role;
use App\Models\Store;
use Halogen\Tenancy\HasTenants;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Support\Collection;

/** @implements HasTenants<Store> */
class User extends Authenticatable implements HasTenants
{
    /** @return BelongsToMany<Store, $this> */
    public function stores(): BelongsToMany
    {
        return $this->belongsToMany(Store::class);
    }

    public function panelTenants(): Collection
    {
        return $this->openStores()->orderBy('name')->get();
    }

    public function canAccessTenant(Model $tenant): bool
    {
        return $this->openStores()->whereKey($tenant->getKey())->exists();
    }

    /** @return Builder<Store> */
    protected function openStores(): Builder
    {
        return $this->role === Role::Admin ? Store::query() : $this->stores()->getQuery();
    }

    protected function casts(): array
    {
        return ['role' => Role::class];
    }
}
// #endregion users-and-access/tenancy/set-up-1
