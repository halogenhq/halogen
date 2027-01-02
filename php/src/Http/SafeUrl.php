<?php

declare(strict_types=1);

namespace Halogen\Http;

use InvalidArgumentException;
use Stringable;

/**
 * What the panel links to of a URL that the host's data may hold: a relative one, or one of a scheme that runs nothing.
 *
 * @internal
 */
final class SafeUrl
{
    /** @param list<string> $schemes Those that it takes beside the panel's own, in lowercase. */
    public static function isSafe(string $url, array $schemes = []): bool
    {
        // A browser skips these, so `java\tscript:` is a script.
        $url = (string) preg_replace('/^[\x00-\x20]+|[\t\r\n]+/', '', $url);
        if (preg_match('/^([a-z][a-z0-9+.-]*):/i', $url, $found) !== 1) {
            return true;
        }

        return match (strtolower($found[1])) {
            'http', 'https' => preg_match('~^https?://[^/?#]~i', $url) === 1,
            'mailto', 'tel' => true,
            default => in_array(strtolower($found[1]), $schemes, true),
        };
    }

    /** A URL that the page may send a request to. */
    public static function isWeb(string $url): bool
    {
        return self::isSafe($url) && preg_match('/^\s*(mailto|tel):/i', $url) !== 1;
    }

    /** The URL that a closure of the host gives, as text or a `ListUrl`, or null without one that is safe. */
    public static function given(mixed $url): ?string
    {
        $url = $url instanceof Stringable ? (string) $url : $url;

        return is_string($url) && $url !== '' && self::isSafe($url) ? $url : null;
    }

    /** The URL that the host's code gives, unless a browser would run it. */
    public static function check(string $url): string
    {
        return self::isSafe($url) ? $url : throw new InvalidArgumentException("[{$url}] is no URL to link to: give a relative one, or one of http, https, mailto or tel.");
    }
}
