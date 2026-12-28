<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\CurrentPanel;
use Halogen\Http\Answers;
use Halogen\Http\RequestId;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\PanelServices;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/**
 * Hands the panel to what runs further in.
 *
 * @internal
 */
final readonly class ServePanel
{
    public function __construct(private Panels $panels, private CurrentTenant $tenant, private Answers $answers) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next, string $id): Response
    {
        $panel = $this->panels->get($id);
        app()->instance(PanelDefinition::class, $panel);
        Auth::shouldUse($panel->guard);
        CurrentPanel::carry($panel->id);
        // A test sends many requests to one application, and to more than one panel. A route keeps its controller, with the services of the request before.
        PanelServices::forget(app());
        $route = $request->route();
        if ($route instanceof Route) {
            $route->flushController();
        }
        $this->tenant->set(null);
        $this->answers->begin($request->isMethodSafe());
        $requestId = RequestId::begin($request);

        $response = $next($request);
        if (! $response->headers->has(RequestId::HEADER)) {
            $response->headers->set(RequestId::HEADER, $requestId);
        }

        return $response;
    }
}
