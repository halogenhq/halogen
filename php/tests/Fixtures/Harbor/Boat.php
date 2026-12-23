<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbor;

use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

#[Guarded([])]
#[UsePolicy(BoatPolicy::class)]
final class Boat extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['weight' => 'decimal:2', 'moored_at' => 'datetime', 'scrapped' => 'boolean'];
    }

    /** @return BelongsTo<Pier, $this> */
    public function pier(): BelongsTo
    {
        return $this->belongsTo(Pier::class);
    }

    /** @return BelongsTo<User, $this> */
    public function owner(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }
}
