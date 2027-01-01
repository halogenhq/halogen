<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Http\Request;

/**
 * A record's version as a browser and the API's clients get it. It holds the route key beside the version, so that one
 * `If-Match` can name several records and the tag of another record never matches.
 *
 * @internal
 */
final class EntityTag
{
    public static function of(string $key, int|string $version): string
    {
        return '"'.rtrim(strtr(base64_encode(json_encode([$key, (string) $version], JSON_THROW_ON_ERROR)), '+/', '-_'), '=').'"';
    }

    /** Whether `If-None-Match` names the tag, which it compares weakly. */
    public static function isHeld(Request $request, string $tag): bool
    {
        $held = array_map(fn (string $one): string => str_starts_with($one, 'W/') ? substr($one, 2) : $one, $request->getETags());

        return in_array('*', $held, true) || in_array($tag, $held, true);
    }

    /** @return array<string>|null The versions that the tags name, by key, or null for `*`, which names any. */
    public static function read(string $tags): ?array
    {
        if (trim($tags) === '*') {
            return null;
        }
        $versions = [];
        // A weak tag names no version that a write can go over.
        preg_match_all('/(?:^|,)\s*"([^"]*)"\s*(?=,|$)/', $tags, $strong);
        foreach ($strong[1] as $tag) {
            $pair = json_decode((string) base64_decode(strtr($tag, '-_', '+/'), true), true);
            if (is_array($pair) && array_is_list($pair) && count($pair) === 2 && is_string($pair[0]) && is_string($pair[1])) {
                $versions[$pair[0]] ??= $pair[1];
            }
        }

        return $versions;
    }

    /** The version that the tags name for a record, by its key: null for any, and a blank one, which no record has, for none. */
    public static function version(string $tags, string $key): ?string
    {
        $versions = self::read($tags);

        return $versions === null ? null : $versions[$key] ?? '';
    }
}
