<?php

declare(strict_types=1);

namespace App\Models;

use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Illuminate\Database\Eloquent\Attributes\RouteKey;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasManyThrough;

#[RouteKey('slug')]
final class Category extends Model
{
    /** The section's color in the panel: that of its series in the chart of each week's posts, which takes the theme's chart colors by name. */
    public function swatch(): Color|CustomColor|null
    {
        return match ($this->slug) {
            'news' => Color::Primary,
            'opinion' => new CustomColor('teal'),
            'tutorials' => new CustomColor('orange'),
            default => null,
        };
    }

    /** @return BelongsTo<Publication, $this> */
    public function publication(): BelongsTo
    {
        return $this->belongsTo(Publication::class);
    }

    /** @return BelongsTo<self, $this> */
    public function parent(): BelongsTo
    {
        return $this->belongsTo(self::class, 'parent_id');
    }

    /** @return HasMany<Post, $this> */
    public function posts(): HasMany
    {
        return $this->hasMany(Post::class);
    }

    /** @return HasManyThrough<Comment, Post, $this> */
    public function comments(): HasManyThrough
    {
        return $this->hasManyThrough(Comment::class, Post::class);
    }
}
