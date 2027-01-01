<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * An address that visitors asked for and that the website has no page at.
 *
 * @property int $id
 * @property string $path
 * @property int $hits How many visits asked for it, at least.
 * @property string|null $linked_from The page that a visitor came from: one of the website's own, or else the first that a browser named.
 * @property bool $has_own_link Whether a page of the website itself links to it.
 * @property Carbon $first_seen_at
 * @property Carbon $last_seen_at
 * @property Carbon|null $ignored_at
 */
#[UsePolicy(MissingPagePolicy::class)]
final class MissingPage extends Model
{
    public $timestamps = false;

    protected $table = 'halogen_missing_pages';

    /** @var list<string> */
    protected $fillable = ['path', 'hits', 'linked_from', 'has_own_link', 'first_seen_at', 'last_seen_at', 'ignored_at'];

    /** @internal Forgets the pages that a redirect of the address answers. */
    public static function forget(string $from): void
    {
        $section = Address::section($from);
        self::query()->where(fn (Builder $pages) => $section === null
            ? $pages->where('path', $from)
            // LIKE escapes its wildcards in another way on each database.
            : $pages->where('path', $section)->orWhereRaw('substr(path, 1, ?) = ?', [mb_strlen($section) + 1, "{$section}/"]))->delete();
    }

    protected function casts(): array
    {
        return ['hits' => 'integer', 'has_own_link' => 'boolean', 'first_seen_at' => 'datetime', 'last_seen_at' => 'datetime', 'ignored_at' => 'datetime'];
    }
}
