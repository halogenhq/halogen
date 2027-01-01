<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\Audience;
use App\Enums\Level;
use App\Enums\MeetupKind;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Casts\AsEnumCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use Illuminate\Support\Collection;
use Spatie\MediaLibrary\HasMedia;
use Spatie\MediaLibrary\InteractsWithMedia;
use Spatie\MediaLibrary\MediaCollections\Models\Media;
use Spatie\Tags\HasTags;

/**
 * @property Collection<int, Audience> $audiences
 * @property list<array{name: string, topic: string, minutes: int, email?: string|null, keynote?: bool, github?: string|null, headshot?: string|null}> $speakers
 */
#[Hidden(['stream_key'])]
final class Meetup extends Model implements HasMedia
{
    use HasTags;
    use InteractsWithMedia;

    /** @return BelongsTo<Venue, $this> */
    public function venue(): BelongsTo
    {
        return $this->belongsTo(Venue::class);
    }

    /** @return HasMany<AgendaItem, $this> */
    public function agendaItems(): HasMany
    {
        return $this->hasMany(AgendaItem::class);
    }

    /**
     * The newsletter's issues that lead with the meetup.
     *
     * @return MorphMany<Issue, $this>
     */
    public function issues(): MorphMany
    {
        return $this->morphMany(Issue::class, 'lead');
    }

    /** Whether the evening took place in a venue's room, which the organisers hand back. */
    public function hasUsedItsRoom(): bool
    {
        return $this->venue_id !== null && $this->cancelled_at === null && $this->starts_at->lessThanOrEqualTo(now());
    }

    public function registerMediaCollections(): void
    {
        $this->addMediaCollection('photos')->useDisk('public')->acceptsMimeTypes(['image/jpeg', 'image/png', 'image/webp']);
    }

    /** What the lists and the meetup's page draw. */
    public function registerMediaConversions(?Media $media = null): void
    {
        $this->addMediaConversion('thumb')->performOnCollections('photos')->width(320);
    }

    protected function casts(): array
    {
        return [
            'capacity' => 'integer',
            'reserved_seats' => 'integer',
            'price' => 'integer',
            'kind' => MeetupKind::class,
            'level' => Level::class,
            'starts_at' => 'datetime',
            'ends_at' => 'datetime',
            'registration_closes_at' => 'datetime',
            'online' => 'boolean',
            'stream_key' => 'encrypted',
            'paid' => 'boolean',
            'hashtags' => 'array',
            'languages' => 'array',
            'audiences' => AsEnumCollection::of(Audience::class),
            'description' => 'array',
            'slides' => 'array',
            'slide_names' => 'array',
            'speakers' => 'array',
            'cancelled_at' => 'datetime',
        ];
    }
}
