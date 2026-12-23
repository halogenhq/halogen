<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

/** A tenant with a picture of its own, such as its logo. The tenant menu shows its initials without one. */
interface HasTenantAvatar
{
    public function tenantAvatarUrl(): ?string;
}
