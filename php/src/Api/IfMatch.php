<?php

declare(strict_types=1);

namespace Halogen\Api;

use Closure;
use Halogen\Http\EntityTag;
use Illuminate\Http\Request;
use Symfony\Component\HttpKernel\Exception\PreconditionRequiredHttpException;

/**
 * The versions that a write of the API goes over.
 *
 * @internal
 */
final class IfMatch
{
    /**
     * Whether a version is the one that the request names for the record.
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
     * The version that the request names for a record, by its key. Null for `*`.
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
        return EntityTag::read($request->headers->get('If-Match') ?? throw self::required());
    }

    private static function required(): PreconditionRequiredHttpException
    {
        return new PreconditionRequiredHttpException('Send the record\'s `ETag`, as reading it answers it, in `If-Match`, so that the write can\'t overwrite a change you haven\'t read.');
    }
}
