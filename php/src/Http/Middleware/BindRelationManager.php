<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Action\Page;
use Halogen\Http\Failure;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Symfony\Component\HttpFoundation\Response;

/**
 * Finds the owner of a relation's URL in its resource's scope and asks its policy, before anything of the relation is
 * read. The rest of the route's resource is what the relation relates.
 *
 * @internal
 */
final readonly class BindRelationManager
{
    public function __construct(private PanelResources $resources, private RelationManagers $managers, private ResourceAccess $access) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $route = $request->route();
        abort_unless($route instanceof Route, Response::HTTP_NOT_FOUND);
        Failure::keepsStatus($request);
        ['resource' => $class, 'owner' => $key, 'relation' => $name] = array_map(fn (mixed $value): string => is_string($value) ? $value : '', $route->parameters()) + ['resource' => '', 'owner' => '', 'relation' => ''];
        $holder = $this->resources->get($class);
        $isViewing = $request->isMethod('GET') && $request->query('operation') === 'view';
        $manager = array_find($this->managers->of($holder), fn (RegisteredManager $one): bool => $one->name === $name) ?? abort(Response::HTTP_NOT_FOUND);
        // The related records of a manager's own page change for whoever may view their owner.
        $ability = $isViewing || $manager->isPage ? 'view' : 'update';
        abort_unless($manager->isPage || $manager->isShownOn($isViewing ? Page::View : Page::Edit), Response::HTTP_NOT_FOUND);
        $owner = RecordQuery::ofRoute($holder, $key, isInTrash: $ability === 'view')->firstOrFail();
        $this->access->authorize($holder, $ability, $owner);
        $related = $this->resources->ofModel($manager->related()) ?? abort(Response::HTTP_NOT_FOUND);
        $this->access->authorize($related, 'viewAny');
        abort_unless($manager->manager->isVisible($owner), Response::HTTP_NOT_FOUND);

        $route->setParameter('resource', $this->resources->bind($this->managers->bind($holder, $manager, $owner, $ability, $isViewing, $related)));
        // Laravel passes a route's parameters to a controller by their order.
        $route->forgetParameter('owner');
        $route->forgetParameter('relation');
        // A test's next request, or a long-lived server's, may name another record on the same route.
        $route->flushController();
        Failure::followsDefault($request);

        return $next($request);
    }
}
