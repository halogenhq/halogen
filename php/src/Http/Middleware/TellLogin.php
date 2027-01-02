<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Accounts\Impersonation;
use Halogen\Accounts\LoginTrail;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Http\PanelAccess;
use Halogen\Http\PanelGuard;
use Halogen\Http\SessionUse;
use Halogen\PanelDefinition;
use Halogen\Support\RecordKey;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/**
 * Logs a login on a page of the application's, or through its own guard, once the panel lets the user in.
 *
 * @internal
 */
final readonly class TellLogin
{
    public function __construct(private PanelDefinition $panel, private LoginTrail $trail, private PanelGuard $guard, private PanelAccess $access, private SecondFactors $factors) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $user = SessionUse::isReadOnly($request) ? null : Auth::user();
        // One whom a test acts as isn't in the session.
        if ($user === null || $this->guard->isSession() && ! $this->guard->isHeld($request)) {
            return $next($request);
        }
        $actor = Impersonation::by($this->panel->guard, $request->session()) ?? RecordKey::of($user->getAuthIdentifier());
        if (! $this->trail->hasTold($this->panel, $actor) && $this->access->admits($user) && ! $this->factors->awaitsChallenge($request, $user)) {
            $this->trail->tell($this->panel, $actor);
        }

        return $next($request);
    }
}
