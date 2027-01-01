<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\Stage;
use App\Enums\Visibility;
use App\Events\PostPublished;
use App\Events\PostWithdrawn;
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
        // The syndication partners hear as a post comes out and as it's taken back, whether by the form, an action or a colleague's page.
        self::created(function (Post $post): void {
            if (self::isOut($post->published, $post->visibility)) {
                PostPublished::dispatch($post);
            }
        });
        self::updated(function (Post $post): void {
            $wasOut = self::isOut((bool) $post->getOriginal('published'), $post->getOriginal('visibility'));
            $isOut = self::isOut($post->published, $post->visibility);
            match (true) {
                $isOut && ! $wasOut => PostPublished::dispatch($post),
                $wasOut && ! $isOut => PostWithdrawn::dispatch($post),
                default => null,
            };
        });
    }

    /** Partners hear of what every reader may see. A post made without a visibility has the column's default, public. */
    private static function isOut(?bool $published, ?Visibility $visibility): bool
    {
        return $published === true && ($visibility ?? Visibility::Public) === Visibility::Public;
    }

    /**
     * The post as the partners hear of it.
     *
     * @return array<string, mixed>
     */
    public function summary(): array
    {
        return [
            'id' => $this->id,
            'title' => $this->title,
            'url' => route('posts.show', ['publication' => $this->publication()->sole(), 'slug' => $this->slug]),
            'published_at' => $this->published_at?->toIso8601ZuluString(),
        ];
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
    public function linkColumn(): string
    {
        return 'slug';
    }

    public function link(string $value): string
    {
        return '/read/'.Publication::query()->whereKey($this->publication_id)->sole(['slug'])->slug."/{$value}";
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
