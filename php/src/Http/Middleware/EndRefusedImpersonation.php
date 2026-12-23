<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Accounts\Impersonation;
use Halogen\Http\PanelGuard;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Logs out a browser whose impersonator may no longer act as others. The session's own check asks for the password of the
 * user logged in alone.
 *
 * @internal
 */
final readonly class EndRefusedImpersonation
{
    public function __construct(private Impersonation $impersonation, private PanelGuard $guard) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        if (! $this->impersonation->isAllowed($request)) {
            $this->guard->guard()->logoutCurrentDevice();
            $request->session()->flush();
        }

        return $next($request);
    }
}
