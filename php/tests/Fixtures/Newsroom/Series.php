<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Attributes\Unguarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\MorphTo;

#[Unguarded]
#[UsePolicy(SeriesPolicy::class)]
class Series extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['icon' => Icon::class];
    }

    /** @return BelongsTo<Publication, $this> */
    public function publication(): BelongsTo
    {
        return $this->belongsTo(Publication::class);
    }

    /** @return BelongsTo<Issue, $this> */
    public function issue(): BelongsTo
    {
        return $this->belongsTo(Issue::class);
    }

    /** @return BelongsTo<self, $this> */
    public function parent(): BelongsTo
    {
        return $this->belongsTo(self::class);
    }

    /** @return BelongsToMany<Tag, $this, SeriesTag> */
    public function tags(): BelongsToMany
    {
        return $this->belongsToMany(Tag::class)->using(SeriesTag::class);
    }

    /** @return BelongsToMany<Editor, $this> */
    public function editors(): BelongsToMany
    {
        return $this->belongsToMany(Editor::class, 'series_user', 'series_id', 'user_id');
    }

    /** @return MorphTo<Model, $this> */
    public function lead(): MorphTo
    {
        return $this->morphTo();
    }
}
