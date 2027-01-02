<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Accounts\PasswordConfirmation;
use Halogen\Http\PanelGuard;
use Halogen\Http\SessionUse;
use Halogen\Http\TabAnswers;
use Halogen\PanelDefinition;
use Illuminate\Auth\AuthenticationException;
use Illuminate\Contracts\Auth\Authenticatable;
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
    // The user whom the application's guard last let in to a panel with this session.
    private const string ENTERED = 'halogen.guarded';

    /** @param Request $request */
    public function handle($request, Closure $next): mixed
    {
        if (! app(PanelGuard::class)->isSession()) {
            $session = $request->session();
            $before = $session->all();
            $user = Auth::user();
            if ($user !== null) {
                self::enter($request, $user);
            }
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

    /**
     * Laravel's session guard gives the session another ID and CSRF token as somebody logs in. Another guard leaves it as it was
     * for the user before, so the panel does that here, and drops what the session holds without naming whose it is.
     */
    private static function enter(Request $request, Authenticatable $user): void
    {
        $session = $request->session();
        $key = self::ENTERED.'.'.app(PanelDefinition::class)->id;
        $last = $session->get($key);
        if ($last === $user->getAuthIdentifier()) {
            return;
        }
        if ($last !== null) {
            $session->regenerate(destroy: true);
            $factors = app(SecondFactorSession::class);
            $factors->forget($request);
            $factors->forgetPassed($request);
            app(PasswordConfirmation::class)->forget($request);
            $session->forget('url.intended');
            TabAnswers::forget($session);
        } elseif (SessionUse::isReadOnly($request)) {
            return;
        }
        $session->put($key, $user->getAuthIdentifier());
    }

    // The host's callback asks for its own login route, which it may not have.
    protected function redirectTo(Request $request): null
    {
        return null;
    }
}
