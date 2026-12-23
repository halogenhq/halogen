<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

/** A tenant with a line above its name in the tenant menu, such as "Current store", in the request's language. */
interface HasCurrentTenantLabel
{
    public function currentTenantLabel(): ?string;
}
