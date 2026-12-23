<?php

declare(strict_types=1);

namespace Halogen\Api;

use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpKernel\Exception\PreconditionRequiredHttpException;

/**
 * A record's `ETag`. It holds the route key beside the version, so that one `If-Match` can name several records and the
 * tag of another record never matches.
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

    /**
     * Whether a version is the one that `If-Match` names for the record.
     *
     * @return Closure(int|string|null): bool
     */
    public static function matching(Request $request, string $key): Closure
    {
        // A record without a version takes a write as it comes.
        return function (int|string|null $version) use ($request, $key): bool {
            if ($version === null) {
                return true;
            }
            $sent = self::sent($request);

            return $sent === null || ($sent[$key] ?? null) === (string) $version;
        };
    }

    /**
     * The version that `If-Match` names for a record, by its key. Null for `*`.
     *
     * @return Closure(string): (string|null)
     */
    public static function versions(Request $request): Closure
    {
        return function (string $key) use ($request): ?string {
            $sent = self::sent($request);

            return $sent === null ? null : $sent[$key] ?? throw self::required();
        };
    }

    /** @return array<string>|null By key, or null for any. */
    private static function sent(Request $request): ?array
    {
        $header = $request->headers->get('If-Match') ?? throw self::required();
        if (trim($header) === '*') {
            return null;
        }
        $versions = [];
        // A weak tag names no version that a write can go over.
        preg_match_all('/(?:^|,)\s*"([^"]*)"\s*(?=,|$)/', $header, $tags);
        foreach ($tags[1] as $tag) {
            $pair = json_decode((string) base64_decode(strtr($tag, '-_', '+/'), true), true);
            if (is_array($pair) && array_is_list($pair) && count($pair) === 2 && is_string($pair[0]) && is_string($pair[1])) {
                $versions[$pair[0]] ??= $pair[1];
            }
        }

        return $versions;
    }

    private static function required(): PreconditionRequiredHttpException
    {
        return new PreconditionRequiredHttpException('Send the record\'s `ETag`, as reading it answers it, in `If-Match`, so that the write can\'t overwrite a change you haven\'t read.');
    }
}
