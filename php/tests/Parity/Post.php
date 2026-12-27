<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Support\Carbon;

/**
 * The corpus's post. No table holds it.
 *
 * @property int $id
 * @property string $title
 * @property string $slug
 * @property string $status
 * @property string $stage
 * @property string|null $excerpt
 * @property string|null $keywords
 * @property string|null $category
 * @property list<string> $tags
 * @property string|null $cover
 * @property bool $published
 * @property bool $featured
 * @property bool $sponsored
 * @property float|null $fee
 * @property int|null $reading_time
 * @property int $fee_cents
 * @property int $views
 * @property int $position
 * @property Carbon $created_at
 * @property int $author_id
 * @property string|null $accent_color
 * @property string|null $content
 * @property string $body
 * @property list<array<string, mixed>> $blocks
 * @property string|null $icon
 * @property string|null $newsletter_at
 * @property string|null $cover
 * @property list<string> $gallery
 * @property array<string, mixed>|null $schema_markup
 * @property list<float>|null $fee_range
 * @property list<string> $channels
 * @property array<string, string> $sources
 * @property list<array{string, string}> $links
 * @property list<array{name: string, role: string}> $credits
 * @property Carbon|null $launch_party_at
 * @property Carbon $starts_at
 * @property Carbon $ends_at
 * @property Carbon|null $published_at
 * @property Carbon|null $embargo_on
 */
final class Post extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return [
            'tags' => 'array',
            'credits' => 'array',
            'blocks' => 'array',
            'published' => 'boolean',
            'featured' => 'boolean',
            'sponsored' => 'boolean',
            'fee' => 'float',
            'reading_time' => 'integer',
            'position' => 'integer',
            'author_id' => 'integer',
            'gallery' => 'array',
            'schema_markup' => 'array',
            'fee_range' => 'array',
            'channels' => 'array',
            'sources' => 'array',
            'links' => 'array',
            'launch_party_at' => 'datetime',
            'starts_at' => 'datetime',
            'ends_at' => 'datetime',
            'published_at' => 'datetime',
            'embargo_on' => 'date',
        ];
    }

    /** @return BelongsTo<self, $this> */
    public function parent(): BelongsTo
    {
        return $this->belongsTo(self::class);
    }

    /** @return BelongsTo<User, $this> */
    public function author(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }

    /** @return HasMany<Comment, $this> */
    public function comments(): HasMany
    {
        return $this->hasMany(Comment::class);
    }

    /** @return HasOne<OpeningTalk, $this> */
    public function talk(): HasOne
    {
        return $this->hasOne(OpeningTalk::class);
    }

    /** @return MorphTo<Model, $this> */
    public function lead(): MorphTo
    {
        return $this->morphTo();
    }

    /** @return MorphTo<Model, $this> */
    public function target(): MorphTo
    {
        return $this->morphTo();
    }
}
