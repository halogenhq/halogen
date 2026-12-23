<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\IssueStatus;
use App\Events\IssueReachedReaders;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Support\Facades\DB;
use Spatie\Translatable\HasTranslations;

/** @property list<array{type: string, data: array<string, string|null>}> $sections */
final class Issue extends Model
{
    use HasTranslations;

    /** @var list<string> */
    public array $translatable = ['preheader'];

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

    /** Counts one more reader whom the issue reached, and tells the desk of each whole percent. */
    public function countReached(): void
    {
        // The row stays locked until the count is read, so that two workers never read the same one.
        $reached = DB::transaction(function (): int {
            $this->increment('reached');

            return $this->refresh()->reached ?? 0;
        });
        $percent = fn (int $count): int => intdiv($count * 100, max($this->readers ?? 0, 1));
        if ($percent($reached) !== $percent($reached - 1) && $this->publication !== null) {
            event(new IssueReachedReaders($this->publication->slug, $this->id));
        }
    }

    protected function casts(): array
    {
        return [
            'number' => 'integer',
            'sections' => 'array',
            'track_opens' => 'boolean',
            'status' => IssueStatus::class,
            'send_at' => 'datetime',
            'sent_at' => 'datetime',
        ];
    }
}
