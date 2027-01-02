<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\PanelGuard;
use Illuminate\Auth\AuthenticationException;
use Illuminate\Http\Request;
use Illuminate\Session\Middleware\AuthenticateSession as Middleware;
use Illuminate\Support\Facades\Auth;

/**
 * Logs a user out whose password changed elsewhere, or runs the guard that the application names in place of the session's.
 *
 * @internal
 */
final class AuthenticateSession extends Middleware
{
    /** @param Request $request */
    public function handle($request, Closure $next): mixed
    {
        if (! app(PanelGuard::class)->isSession()) {
            $session = $request->session();
            $before = $session->all();
            Auth::user();
            // A guard of the application's may end its own login, which a request that only reads the session would leave in it.
            $request->attributes->set(self::class, $session->all() !== $before);

            return $next($request);
        }
        try {
            return parent::handle($request, $next);
        } catch (AuthenticationException) {
            // A guest from here on, whom the panel answers as any other.
            return $next($request);
        }
    }

    // The host's callback asks for its own login route, which it may not have.
    protected function redirectTo(Request $request): null
    {
        return null;
    }
}
