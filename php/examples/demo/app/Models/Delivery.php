<?php

declare(strict_types=1);

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

final class Delivery extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['delivered' => 'integer', 'opened' => 'integer', 'bounced' => 'integer'];
    }

    /** @return BelongsTo<Issue, $this> */
    public function issue(): BelongsTo
    {
        return $this->belongsTo(Issue::class);
    }
}
