<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Illuminate\Auth\AuthenticationException;
use Illuminate\Http\Request;
use Illuminate\Session\Middleware\AuthenticateSession as Middleware;

/**
 * Logs a user out whose password changed elsewhere.
 *
 * @internal
 */
final class AuthenticateSession extends Middleware
{
    public function handle($request, Closure $next): mixed
    {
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
