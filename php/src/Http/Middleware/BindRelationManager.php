<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\Failure;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\ManagerAccess;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;

/**
 * Finds the owner of a relation's URL in its resource's scope and asks its policy, before anything of the relation is
 * read. The rest of the route's resource is what the relation relates.
 *
 * @internal
 */
final readonly class BindRelationManager
{
    public function __construct(private PanelResources $resources, private ManagerAccess $access) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $route = $request->route();
        abort_unless($route instanceof Route, Response::HTTP_NOT_FOUND);
        Failure::keepsStatus($request);
        ['resource' => $class, 'owner' => $key, 'relation' => $name] = array_map(fn (mixed $value): string => is_string($value) ? $value : '', $route->parameters()) + ['resource' => '', 'owner' => '', 'relation' => ''];
        $isViewing = $request->isMethod('GET') && $request->query('operation') === 'view';
        $managed = $route->hasParameter('filter') ? $this->filtered($class, $key, $name) : $this->access->open($class, $key, $name, $isViewing);
        $route->setParameter('resource', $this->resources->bind($managed));
        // Laravel passes a route's parameters to a controller by their order.
        $route->forgetParameter('owner');
        $route->forgetParameter('relation');
        // A test's next request, or a long-lived server's, may name another record on the same route.
        $route->flushController();
        Failure::followsDefault($request);

        return $next($request);
    }

    /** The table filters on the View page too, whether or not the user may edit the owner. */
    private function filtered(string $class, string $key, string $name): ManagedResource
    {
        try {
            return $this->access->open($class, $key, $name, isViewing: true);
        } catch (AuthorizationException|HttpExceptionInterface|ModelNotFoundException) {
            return $this->access->open($class, $key, $name);
        }
    }
}
