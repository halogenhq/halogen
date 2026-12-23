<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Membership;
use Halogen\Tenancy\TenantSettings;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class IdentifyTenant
{
    public function __construct(private Membership $membership, private CurrentTenant $current) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $route = $request->route();
        $user = Auth::user();
        abort_unless($route instanceof Route && $user !== null, Response::HTTP_NOT_FOUND);
        $named = $request->isMethod('POST') && str_contains((string) $route->getDomain(), '{tenant}') ? $request->query(TenantSettings::NAMED) : null;
        $this->current->set($this->membership->find($user, is_string($named) ? $named : (string) $route->originalParameter('tenant')) ?? abort(Response::HTTP_NOT_FOUND));
        // Laravel passes a route's parameters to a controller by their order, and a page takes its record's alone.
        $route->forgetParameter('tenant');

        return $next($request);
    }
}
