<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * @property int $id
 * @property string $name
 * @property string $email
 * @property string|null $phone
 * @property string|null $website
 * @property int|null $mentor_id
 * @property string $password
 */
final class User extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['password' => 'hashed'];
    }

    /** @return HasMany<Post, $this> */
    public function posts(): HasMany
    {
        return $this->hasMany(Post::class, 'author_id');
    }

    /** @return BelongsToMany<Post, $this> */
    public function reviews(): BelongsToMany
    {
        return $this->belongsToMany(Post::class);
    }
}
