<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

final class Publication extends Model implements Tenant
{
    public function tenantName(): string
    {
        return 'The Forge';
    }
}
