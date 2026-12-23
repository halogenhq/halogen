<?php

declare(strict_types=1);

namespace App\Models;

// #region users-and-access/tenancy/set-up-1
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

/**
 * @property int $id
 * @property string $name
 * @property string $slug
 */
final class Store extends Model implements Tenant
{
    public function getRouteKeyName(): string
    {
        return 'slug';
    }

    public function tenantName(): string
    {
        return $this->name;
    }
}
// #endregion users-and-access/tenancy/set-up-1
