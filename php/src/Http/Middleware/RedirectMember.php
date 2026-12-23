<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/**
 * Keeps a logged-in user off the pages of a guest.
 *
 * @internal
 */
final readonly class RedirectMember
{
    public function __construct(private PanelDefinition $panel) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        return Auth::check() ? redirect($this->panel->url()) : $next($request);
    }
}
