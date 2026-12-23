<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbor;

use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;

#[Guarded([])]
#[UsePolicy(PierPolicy::class)]
final class Pier extends Model
{
    /** @return HasMany<Boat, $this> */
    public function boats(): HasMany
    {
        return $this->hasMany(Boat::class);
    }

    /** @return BelongsToMany<User, $this> */
    public function wardens(): BelongsToMany
    {
        return $this->belongsToMany(User::class);
    }
}
