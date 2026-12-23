<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\PanelAccess;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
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
            return redirect()->guest(route($login));
        }
        $this->access->inspect($user)->authorize();

        return $next($request);
    }
}
