<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * The corpus's post. No table holds it.
 *
 * @property string $title
 * @property string $slug
 * @property string $status
 * @property string|null $excerpt
 * @property string|null $keywords
 * @property string|null $category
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
}
