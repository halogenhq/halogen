<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

class Publication extends Model implements Tenant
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
