<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/**
 * A user of a panel with tenants.
 *
 * @template TTenant of Model&Tenant
 */
interface HasTenants
{
    /**
     * The tenants that the user belongs to, in the order of the tenant menu.
     *
     * @return Collection<int, TTenant>
     */
    public function panelTenants(): Collection;

    /**
     * Whether the user may open the panel under the tenant, which is otherwise a 404.
     *
     * @param  TTenant  $tenant
     */
    public function canAccessTenant(Model $tenant): bool;
}
