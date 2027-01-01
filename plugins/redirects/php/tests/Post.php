<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

use Halogen\Redirects\HasLink;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\SoftDeletes;

/**
 * @property int $id
 * @property string $title
 * @property string $slug
 */
final class Post extends Model implements HasLink
{
    use SoftDeletes;

    protected $guarded = [];

    public static function at(string $slug): self
    {
        return self::query()->create(['title' => 'A post', 'slug' => $slug]);
    }

    public function linkColumn(): string
    {
        return 'slug';
    }

    public function link(string $value): ?string
    {
        return str_starts_with($value, 'draft') ? null : "/posts/{$value}";
    }
}
