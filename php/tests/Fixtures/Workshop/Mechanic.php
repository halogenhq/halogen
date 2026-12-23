<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * @property int $id
 * @property string $name
 */
#[Guarded([])]
#[UsePolicy(MechanicPolicy::class)]
final class Mechanic extends Model
{
    /** @return HasMany<Repair, $this> */
    public function repairs(): HasMany
    {
        return $this->hasMany(Repair::class);
    }
}
