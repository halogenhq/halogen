<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\Failure;
use Halogen\Http\NestedResources;
use Halogen\PanelResources;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Symfony\Component\HttpFoundation\Response;

/**
 * Finds the parent record of a nested resource's URL in its own resource's scope and asks its policy, before anything
 * under it is read. The rest of the route's resource has that record's alone.
 *
 * @internal
 */
final readonly class BindParent
{
    public function __construct(private PanelResources $resources, private NestedResources $nested) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $route = $request->route();
        abort_unless($route instanceof Route, Response::HTTP_NOT_FOUND);
        Failure::keepsStatus($request);
        [$class, $key, $above] = [$route->parameter('resource'), $route->parameter('parent'), $route->parameter('grandparent')];
        abort_unless(is_string($class) && is_string($key) && ($above === null || is_string($above)), Response::HTTP_NOT_FOUND);
        $route->setParameter('resource', $this->resources->bind($this->nested->under($this->resources->get($class), $key, $above)));
        // Laravel passes a route's parameters to a controller by their order.
        $route->forgetParameter('grandparent');
        $route->forgetParameter('parent');
        // A test's next request, or a long-lived server's, may name another record on the same route.
        $route->flushController();
        Failure::followsDefault($request);

        return $next($request);
    }
}
