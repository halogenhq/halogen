<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\PanelAccess;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Inertia\Inertia;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class AdmitMember
{
    public function __construct(private PanelAccess $access) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next, string $login): Response
    {
        $user = Auth::user();
        if ($user === null) {
            $asked = redirect()->guest(route($login));

            // The host's login page is none of the panel's, so the browser leaves the panel for it.
            return $login === 'login' ? Inertia::location($asked) : $asked;
        }
        $this->access->inspect($user)->authorize();

        return $next($request);
    }
}
