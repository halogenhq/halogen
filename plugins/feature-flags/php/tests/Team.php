<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

/**
 * Whom a flag is for that the first panel isn't told of. The second has a panel for each.
 *
 * @property int $id
 * @property string $name
 */
final class Team extends Model implements Tenant
{
    public $timestamps = false;

    protected $guarded = [];

    public function tenantName(): string
    {
        return $this->name;
    }
}
