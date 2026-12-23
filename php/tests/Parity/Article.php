<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/**
 * The corpus's post by several authors. No table holds it.
 *
 * @property string $title
 */
final class Article extends Model
{
    /** @return BelongsToMany<User, $this> */
    public function author(): BelongsToMany
    {
        return $this->belongsToMany(User::class);
    }

    public function getMorphClass(): string
    {
        return 'article';
    }
}
