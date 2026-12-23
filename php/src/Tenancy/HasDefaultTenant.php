<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Illuminate\Database\Eloquent\Model;

/**
 * A user who chooses the tenant that the panel's own path leads to, which is otherwise the first of their tenants.
 *
 * @template TTenant of Model&Tenant
 */
interface HasDefaultTenant
{
    /** @return TTenant|null */
    public function defaultTenant(): ?Model;
}
