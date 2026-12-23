<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\IssueStatus;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;

final class Issue extends Model
{
    /** @return BelongsTo<Publication, $this> */
    public function publication(): BelongsTo
    {
        return $this->belongsTo(Publication::class);
    }

    /** @return MorphTo<Model, $this> */
    public function lead(): MorphTo
    {
        return $this->morphTo();
    }

    protected function casts(): array
    {
        return [
            'number' => 'integer',
            'preheader' => 'array',
            'sections' => 'array',
            'track_opens' => 'boolean',
            'status' => IssueStatus::class,
            'send_at' => 'datetime',
            'sent_at' => 'datetime',
        ];
    }
}
