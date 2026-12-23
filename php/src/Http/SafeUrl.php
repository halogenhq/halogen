<?php

declare(strict_types=1);

namespace Halogen\Http;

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
}
