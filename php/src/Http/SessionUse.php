<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Http\Controllers\AnswerController;
use Halogen\Http\Controllers\BroadcastingController;
use Halogen\Http\Controllers\CollaborationController;
use Halogen\Http\Controllers\ConfirmPasswordController;
use Halogen\Http\Controllers\ConversationController;
use Halogen\Http\Controllers\DiscussionController;
use Halogen\Http\Controllers\MultiFactorAuthenticationController;
use Halogen\Http\Controllers\UploadController;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Inertia\Support\Header;

/**
 * What a request does to the session. Laravel writes the whole session back, so a request that the page sends by itself
 * would undo what a save beside it wrote, and take the toast that waits for the next page.
 */
final class SessionUse
{
    // The renderer sends it with a write and with a visit that the user starts on the page, such as a search.
    private const string SAVES = 'X-Halogen-Save-Session';

    // They answer the page's own code, and leave the toast of a save to its page.
    private const array READERS = [AnswerController::class, BroadcastingController::class, CollaborationController::class, ConversationController::class, DiscussionController::class, UploadController::class];

    /** Whether the panel drops what the request writes to its session. */
    public static function isReadOnly(Request $request): bool
    {
        return self::isReload($request) || $request->isMethod('GET') && ($request->prefetch() || self::isJson($request)) || LiveRequests::isLive($request) || self::isOf($request, self::READERS);
    }

    /** @param list<class-string> $controllers A resource may be named as any of their routes is. */
    private static function isOf(Request $request, array $controllers): bool
    {
        $route = $request->route();

        return $route instanceof Route && in_array($route->getControllerClass(), $controllers, true);
    }

    /** @internal Whether a script reads the answer, where a visit follows it to a page. */
    public static function isFetch(Request $request): bool
    {
        return $request->expectsJson() && ! $request->hasHeader(Header::INERTIA);
    }

    // What a field reads beside its page, such as its options. A factor's set-up may ask who it is first, and keeps the page to
    // return to. The confirmation keeps the passkey's challenge and that it sent a code.
    private static function isJson(Request $request): bool
    {
        return $request->wantsJson() && ! $request->hasHeader(Header::INERTIA) && ! self::isOf($request, [ConfirmPasswordController::class, MultiFactorAuthenticationController::class]);
    }

    /** @internal Whether the page sent the request by itself, as a poll and a deferred prop's are. */
    public static function isReload(Request $request): bool
    {
        return $request->isMethod('GET') && $request->hasHeader(Header::INERTIA)
            && $request->hasHeader(Header::PARTIAL_COMPONENT) && ! $request->hasHeader(self::SAVES);
    }
}
