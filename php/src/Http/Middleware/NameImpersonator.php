<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Accounts\Impersonation;
use Halogen\Events\Origin;
use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Keeps who acts as the user logged in, for the activity log and the jobs that the request queues.
 *
 * @internal
 */
final readonly class NameImpersonator
{
    public function __construct(private PanelDefinition $panel) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $impersonator = Impersonation::by($this->panel->guard, $request->session());

        return $impersonator === null ? $next($request) : Origin::ofImpersonation($impersonator)->during(fn (): Response => $next($request));
    }
}
