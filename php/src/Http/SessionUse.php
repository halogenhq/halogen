<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Http\Request;
use Inertia\Support\Header;

/**
 * What a request does to the session. Laravel writes the whole session back, so a request that the page sends by itself
 * would undo what a save beside it wrote, and take the toast that waits for the next page.
 */
final class SessionUse
{
    // The renderer sends it with a write and with a visit that the user starts on the page, such as a search.
    private const string SAVES = 'X-Halogen-Save-Session';

    /** Whether the panel drops what the request writes to its session. */
    public static function isReadOnly(Request $request): bool
    {
        return self::isReload($request) || $request->isMethod('GET') && ($request->prefetch() || self::isJson($request)) || LiveRequests::isLive($request) || $request->routeIs('halogen.*.broadcasting.auth');
    }

    // What a field reads beside its page, such as its options.
    private static function isJson(Request $request): bool
    {
        return $request->wantsJson() && ! $request->hasHeader(Header::INERTIA);
    }

    /** @internal Whether the page sent the request by itself, as a poll and a deferred prop's are. */
    public static function isReload(Request $request): bool
    {
        return $request->isMethod('GET') && $request->hasHeader(Header::INERTIA)
            && $request->hasHeader(Header::PARTIAL_COMPONENT) && ! $request->hasHeader(self::SAVES);
    }
}
