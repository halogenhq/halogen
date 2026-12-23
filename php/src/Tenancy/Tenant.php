<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

/** A model that a panel's `tenant()` names, such as a publication. Its route key is its segment in the panel's URLs. */
interface Tenant
{
    /** The name that the tenant menu shows. */
    public function tenantName(): string;
}
