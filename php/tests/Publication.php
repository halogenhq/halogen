<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

/**
 * @property int $id
 * @property string $name
 */
final class Publication extends Model implements Tenant
{
    public $timestamps = false;

    protected $guarded = [];

    public function tenantName(): string
    {
        return $this->name;
    }
}
