<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Models;

use Halogen\Tests\Fixtures\Policies\BookingPolicy;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

#[UsePolicy(BookingPolicy::class)]
class Booking extends Model
{
    /** @return BelongsTo<Member, $this> */
    public function member(): BelongsTo
    {
        return $this->belongsTo(Member::class);
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return [
            'paid' => 'boolean',
            'price' => 'integer',
            'capacity' => 'integer',
            'reserved' => 'integer',
            'starts_at' => 'datetime',
            'closes_at' => 'datetime',
            'announced_on' => 'date',
            'tags' => 'array',
            'pin' => 'hashed',
        ];
    }
}
