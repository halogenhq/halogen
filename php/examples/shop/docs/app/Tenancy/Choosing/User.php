<?php

declare(strict_types=1);

namespace Docs\Tenancy\Choosing;

use App\Models\Store;
use Docs\Tenancy\User as Member;
use Halogen\Tenancy\HasDefaultTenant;

/** @implements HasDefaultTenant<Store> */
final class User extends Member implements HasDefaultTenant
{
    // #region users-and-access/tenancy/default-tenant
    public function defaultTenant(): ?Store
    {
        return $this->openStores()->oldest()->oldest('id')->first();
    }
    // #endregion users-and-access/tenancy/default-tenant
}
