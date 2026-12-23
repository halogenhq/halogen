<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;

/** The tenant that the request's URL names, once the panel knows that the user belongs to it. */
#[Scoped]
final class CurrentTenant
{
    private (Model&Tenant)|null $tenant = null;

    public function get(): (Model&Tenant)|null
    {
        return $this->tenant;
    }

    /** @internal */
    public function set((Model&Tenant)|null $tenant): void
    {
        $this->tenant = $tenant;
    }
}
