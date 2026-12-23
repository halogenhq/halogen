<?php

declare(strict_types=1);

namespace Docs\Tenancy\Labelled;

// #region users-and-access/tenant-pages/current-tenant-label
use Halogen\Tenancy\HasCurrentTenantLabel;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

final class Store extends Model implements HasCurrentTenantLabel, Tenant
{
    public function tenantName(): string
    {
        return $this->name;
    }

    public function currentTenantLabel(): string
    {
        return 'Current store';
    }
}
// #endregion users-and-access/tenant-pages/current-tenant-label
