<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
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

    /** Without its host, its query string and a trailing slash, decoded: `https://example.com/b%C3%A0i/?utm=x` is `/bài`. */
    public static function pathOf(string $link): string
    {
        $link = trim($link);
        $path = ! str_starts_with($link, '/') && str_contains($link, '://') ? '/'.Str::after(Str::after($link, '://').'/', '/') : $link;
        $path = '/'.trim((string) preg_replace('/[?#].*$/s', '', $path), '/');
        $decoded = rawurldecode($path);

        // No database keeps a path that decodes to anything but text.
        return preg_match('/^[^\x00-\x1F\x7F]*$/Du', $decoded) === 1 ? $decoded : $path;
    }

    /**
     * Answers a request that the website has no page for with the redirect of its address.
     * Null when the address has none, or one that leads in a circle or to another website.
     */
    public static function answer(Request $request): ?RedirectResponse
    {
        $path = self::pathOf($request->getPathInfo());
        $redirect = self::from($path);
        $target = $redirect?->target($request->server->getString('QUERY_STRING'));
        if ($redirect === null || $target === null) {
            return null;
        }
        $passed = [$path => true];
        for ($next = $redirect; $next !== null; $next = self::from($path)) {
            $path = self::pathOf($next->to_path);
            if (isset($passed[$path])) {
                return null;
            }
            $passed[$path] = true;
        }

        // A browser that kept a 301 would never see the post take its old headline back.
        return new RedirectResponse($target, $redirect->status->code(), ['Cache-Control' => 'no-cache']);
    }

    private static function from(string $path): ?self
    {
        return self::query()->where('from_path', $path)->first();
    }

    /** With the query string that the reader came with. Null for an address that the form refuses. */
    private function target(string $query): ?string
    {
        // A browser reads // and /\ as another website's address, once it dropped the control characters.
        if (preg_match('~^/(?![/\\\\])[^\x00-\x1F\x7F]*$~D', $this->to_path) !== 1) {
            return null;
        }
        $address = Str::before($this->to_path, '#');
        $fragment = Str::substr($this->to_path, Str::length($address));
        if ($query !== '') {
            $address .= (str_contains($address, '?') ? '&' : '?').$query;
        }

        return (string) preg_replace_callback('/[^\x21-\x7E]/', fn (array $byte): string => rawurlencode($byte[0]), $address.$fragment);
    }

    protected function casts(): array
    {
        return ['status' => Status::class];
    }
}
