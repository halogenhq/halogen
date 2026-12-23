<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Support\Carbon;

/**
 * The corpus's post. No table holds it.
 *
 * @property int $id
 * @property string $title
 * @property string $slug
 * @property string $status
 * @property string|null $excerpt
 * @property string|null $keywords
 * @property string|null $category
 * @property list<string> $tags
 * @property string|null $cover
 * @property list<string> $gallery
 * @property bool $published
 * @property bool $featured
 * @property bool $sponsored
 * @property float|null $fee
 * @property int|null $reading_time
 * @property int $author_id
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
            'gallery' => 'array',
            'published' => 'boolean',
            'featured' => 'boolean',
            'sponsored' => 'boolean',
            'fee' => 'float',
            'reading_time' => 'integer',
            'author_id' => 'integer',
            'published_at' => 'datetime',
            'embargo_on' => 'date',
        ];
    }

    /** @return BelongsTo<User, $this> */
    public function author(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }
}
