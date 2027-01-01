<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Support\Str;

/**
 * The website's addresses, as the tables hold them.
 *
 * @internal
 */
final class Address
{
    /** How many characters of an address the tables hold. */
    public const int LONGEST = 512;

    /** From its path on, without its scheme and host: `https://example.com/about/?tab=team` is `/about/?tab=team`. */
    public static function relative(string $link): string
    {
        $link = trim($link);
        if (str_starts_with($link, '/')) {
            return $link;
        }

        return '/'.(str_contains($link, '://') ? explode('/', Str::after($link, '://'), 2)[1] ?? '' : $link);
    }

    /** Without its scheme and host, its query string and a trailing slash, decoded: `https://example.com/b%C3%A0i/?utm=x` is `/bài`. */
    public static function pathOf(string $link): string
    {
        $path = rtrim((string) preg_replace('/[?#].*$/s', '', self::relative($link)), '/');
        $path = $path === '' ? '/' : $path;
        $decoded = rawurldecode($path);

        // No database keeps a path that decodes to anything but text.
        return preg_match('/^[^\x00-\x1F\x7F]*$/Du', $decoded) === 1 ? $decoded : $path;
    }

    public static function fits(string $address): bool
    {
        return mb_strlen($address) <= self::LONGEST;
    }

    /** What comes before the `/*` that a pattern ends in: `/blog` of `/blog/*`. */
    public static function section(string $address): ?string
    {
        return str_ends_with($address, '/*') ? substr($address, 0, -2) : null;
    }

    /** Whether the `*` of the address, if it has one, is the whole of its last segment. */
    public static function hasValidWildcard(string $address): bool
    {
        return ! str_contains(self::section($address) ?? $address, '*');
    }

    /** @return list<string> The addresses that a redirect of the path may have, the nearest first: `/a/b`, `/a/b/*`, `/a/*` and `/*`. */
    public static function candidates(string $path): array
    {
        $addresses = [$path];
        $section = rtrim($path, '/');
        while (true) {
            $addresses[] = "{$section}/*";
            $slash = strrpos($section, '/');
            if ($slash === false) {
                break;
            }
            $section = substr($section, 0, $slash);
        }

        return array_values(array_filter($addresses, self::fits(...)));
    }

    /** Where a redirect leads the path: a `*` of `$to` takes what the path has past the section of `$from`. */
    public static function filled(string $from, string $to, string $path): string
    {
        [$old, $section] = [self::section($from), self::section($to)];
        if ($old === null || $section === null) {
            return $to;
        }
        $rest = ltrim(substr($path, strlen($old)), '/');
        if ($rest === '') {
            return $section === '' ? '/' : $section;
        }

        return "{$section}/".implode('/', array_map(rawurlencode(...), explode('/', $rest)));
    }

    /**
     * Whether the address is a path of the website, or an address of one of the origins.
     *
     * @param  list<string>  $origins
     */
    public static function isAllowed(string $address, array $origins): bool
    {
        if (preg_match('/[\x00-\x1F\x7F]/', $address) === 1) {
            return false;
        }
        if (str_starts_with($address, '/')) {
            // A browser reads these as another website's address.
            return ! str_starts_with($address, '//') && ! str_starts_with($address, '/\\');
        }

        return array_any($origins, fn (string $origin): bool => $address === $origin || str_starts_with($address, $origin) && str_contains('/?#', $address[strlen($origin)]));
    }

    /** Whether it is a scheme and a host with nothing after them, as in `https://shop.example`. */
    public static function isOrigin(string $origin): bool
    {
        $parts = parse_url($origin) ?: [];
        [$scheme, $host] = [$parts['scheme'] ?? '', $parts['host'] ?? ''];

        return in_array($scheme, ['http', 'https'], true) && $host !== '' && $origin === "{$scheme}://{$host}".(isset($parts['port']) ? ":{$parts['port']}" : '');
    }

    /** As a Location header holds it, with the query string that the visitor came with. */
    public static function location(string $address, string $query): string
    {
        $path = Str::before($address, '#');
        $fragment = substr($address, strlen($path));
        if ($query !== '') {
            $path .= (str_contains($path, '?') ? '&' : '?').$query;
        }

        return (string) preg_replace_callback('/[^\x21-\x7E]/', fn (array $byte): string => rawurlencode($byte[0]), $path.$fragment);
    }
}
