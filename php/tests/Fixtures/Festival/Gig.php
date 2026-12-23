<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasOne;

/**
 * @property int $id
 * @property string $title
 * @property int $hall_id
 * @property int|null $promoter_id
 */
#[Guarded([])]
#[UsePolicy(FestivalPolicy::class)]
final class Gig extends Model
{
    /** @return BelongsTo<Hall, $this> */
    public function hall(): BelongsTo
    {
        return $this->belongsTo(Hall::class);
    }

    /** @return BelongsTo<Band, $this> */
    public function promoter(): BelongsTo
    {
        return $this->belongsTo(Band::class, 'promoter_id');
    }

    /** @return HasOne<Rider, $this> */
    public function rider(): HasOne
    {
        return $this->hasOne(Rider::class);
    }

    /** @return HasOne<Rider, $this> */
    public function latestRider(): HasOne
    {
        return $this->hasOne(Rider::class)->latestOfMany();
    }
}
