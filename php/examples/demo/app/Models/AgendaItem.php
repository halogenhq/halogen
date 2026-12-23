<?php

declare(strict_types=1);

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

final class AgendaItem extends Model
{
    /** @return BelongsTo<Meetup, $this> */
    public function meetup(): BelongsTo
    {
        return $this->belongsTo(Meetup::class);
    }

    protected function casts(): array
    {
        return [
            'confirmed' => 'boolean',
            'minutes' => 'integer',
        ];
    }
}
