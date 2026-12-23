<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\IssueStatus;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;

/** @property list<array{type: string, data: array<string, string|null>}> $sections */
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

    /** Counts one more reader whom the issue reached. */
    public function countReached(): void
    {
        $this->increment('reached');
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
