<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\SubscriberStatus;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

final class Subscriber extends Model
{
    /** @return BelongsTo<Publication, $this> */
    public function publication(): BelongsTo
    {
        return $this->belongsTo(Publication::class);
    }

    protected function casts(): array
    {
        return [
            'status' => SubscriberStatus::class,
            'interests' => 'array',
            'confirmed_at' => 'datetime',
        ];
    }
}
