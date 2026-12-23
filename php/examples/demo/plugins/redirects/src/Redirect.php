<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;
use Illuminate\Support\Str;

/**
 * An old link of the website that leads to another: a renamed post's, or an editor's own.
 *
 * @property int $id
 * @property int|null $post_id
 * @property string $from_path
 * @property string $to_path
 * @property Status $status
 * @property Carbon|null $created_at
 */
#[UsePolicy(RedirectPolicy::class)]
final class Redirect extends Model
{
    protected $attributes = ['status' => Status::MovedPermanently->value];

    /** @var list<string> */
    protected $fillable = ['post_id', 'from_path', 'to_path', 'status'];

    /** Without its host, its query string and a trailing slash: `https://example.com/posts/a/?utm=x` is `/posts/a`. */
    public static function pathOf(string $link): string
    {
        $link = trim($link);
        $path = str_contains($link, '://') ? '/'.Str::after(Str::after($link, '://').'/', '/') : $link;

        return '/'.trim((string) preg_replace('/[?#].*$/s', '', $path), '/');
    }

    protected function casts(): array
    {
        return ['status' => Status::class];
    }
}
