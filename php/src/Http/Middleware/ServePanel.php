<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/**
 * Hands the panel to what runs further in.
 *
 * @internal
 */
final readonly class ServePanel
{
    public function __construct(private Panels $panels) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next, string $id): Response
    {
        $panel = $this->panels->get($id);
        app()->instance(PanelDefinition::class, $panel);
        Auth::shouldUse($panel->guard);

        return $next($request);
    }
}
