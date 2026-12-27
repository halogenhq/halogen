<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\GuestAccess;
use Halogen\Http\SessionUse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Inertia\Support\Header;
use Symfony\Component\HttpFoundation\Response;

/**
 * Answers a guest's write, and a reload that a page sends by itself, with a 401 rather than the login page, so that the
 * renderer keeps the page whose form holds what the user typed. It runs before the forgery check, which the page's old
 * token fails, and outside Inertia's middleware, whose error page would take the page's place.
 *
 * @internal
 */
final readonly class KeepPageOfEndedSession
{
    public function __construct(private GuestAccess $guests) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $keepsPage = $request->expectsJson()
            || $request->hasHeader(Header::INERTIA) && (! $request->isMethodSafe() || SessionUse::isReload($request));
        if (! $keepsPage || Auth::check() || $this->guests->admits($request)) {
            return $next($request);
        }

        return response()->json(
            ['message' => 'Unauthenticated.', ...($request->attributes->has(EndIdleLogin::class) ? ['reason' => 'idle'] : [])],
            Response::HTTP_UNAUTHORIZED,
            $request->isAttemptingPrecognition() ? ['Precognition' => 'true'] : [],
        );
    }
}
