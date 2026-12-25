<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\Stage;
use App\Enums\Visibility;
use Halogen\Redirects\HasLink;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use Illuminate\Support\Str;

/** @property string|null $search_vector On PostgreSQL alone, from a migration's SQL. */
final class Post extends Model implements HasLink
{
    protected static function booted(): void
    {
        self::saving(function (Post $post): void {
            if ($post->isDirty('title')) {
                $post->slug = Str::slug($post->title);
            }
            if ($post->isDirty('stage') && $post->stage === Stage::InReview && ($post->exists || $post->submitted_at === null)) {
                $post->submitted_at = now();
            }
        });
    }

    /** Whether the website shows the post to anyone: from its publication time through its last day. */
    public function isPublic(): bool
    {
        return $this->published
            && $this->visibility === Visibility::Public
            && ($this->published_at === null || $this->published_at->isPast())
            && ($this->expires_on === null || $this->expires_on->endOfDay()->isFuture());
    }

    /** The website serves a post under the slug of its title. */
    public function linkEnding(string $slug): string
    {
        return Publication::query()->whereKey($this->publication_id)->sole(['slug'])->slug."/{$slug}";
    }

    public static function linkEndings(): array
    {
        $links = [];
        foreach (Publication::query()->get(['id', 'slug']) as $publication) {
            foreach (self::query()->whereBelongsTo($publication)->get(['slug']) as $post) {
                $links[] = "{$publication->slug}/{$post->slug}";
            }
        }

        return $links;
    }

    /** @return BelongsTo<Publication, $this> */
    public function publication(): BelongsTo
    {
        return $this->belongsTo(Publication::class);
    }

    /** @return BelongsTo<User, $this> */
    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }

    /** @return BelongsTo<User, $this> */
    public function reviewer(): BelongsTo
    {
        return $this->belongsTo(User::class, 'reviewer_id');
    }

    /** @return BelongsTo<Category, $this> */
    public function category(): BelongsTo
    {
        return $this->belongsTo(Category::class);
    }

    /** @return BelongsTo<Category, $this> */
    public function subcategory(): BelongsTo
    {
        return $this->belongsTo(Category::class, 'subcategory_id');
    }

    /** @return HasMany<Comment, $this> */
    public function comments(): HasMany
    {
        return $this->hasMany(Comment::class);
    }

    /**
     * The newsletter's issues that lead with the post.
     *
     * @return MorphMany<Issue, $this>
     */
    public function issues(): MorphMany
    {
        return $this->morphMany(Issue::class, 'lead');
    }

    /** @return BelongsToMany<Tag, $this> */
    public function tags(): BelongsToMany
    {
        return $this->belongsToMany(Tag::class, 'post_tag');
    }

    protected function casts(): array
    {
        return [
            'lock_version' => 'integer',
            'reading_time' => 'integer',
            'fee' => 'integer',
            'cover_licensed' => 'boolean',
            'stage' => Stage::class,
            'submitted_at' => 'datetime',
            'published' => 'boolean',
            'published_at' => 'datetime',
            'expires_on' => 'date',
            'visibility' => Visibility::class,
            'comments_enabled' => 'boolean',
            'featured' => 'boolean',
        ];
    }
}
