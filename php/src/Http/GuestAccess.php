<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Http\Controllers\ListController;
use Halogen\Http\Controllers\ResourceController;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Illuminate\Http\Request;
use Illuminate\Http\Response as HttpResponse;
use Illuminate\Routing\Route;
use Illuminate\Support\Facades\Auth;
use Inertia\Inertia;
use Symfony\Component\HttpFoundation\Response;

/**
 * What a guest reads of a panel with `guestAccess()`. A route is closed to them unless it is named here, and its
 * controller asks the policy as it does for a user.
 *
 * @internal
 */
final readonly class GuestAccess
{
    /** @var array<string, string> The ability that each asks for. */
    private const array ROUTES = [
        ResourceController::class.'@index' => 'viewAny',
        ResourceController::class.'@show' => 'view',
        ResourceController::class.'@recordView' => 'view',
        ListController::class.'@expansion' => 'viewAny',
    ];

    public function __construct(private PanelDefinition $panel, private PanelResources $resources, private ResourceAccess $access) {}

    public function admits(Request $request): bool
    {
        $route = $request->route();
        $ability = $route instanceof Route ? self::ROUTES[$route->getActionName()] ?? null : null;
        $class = $route instanceof Route ? $route->defaults['resource'] ?? null : null;
        if (! $this->panel->accounts->admitsGuests || Auth::check() || $ability === null || ! is_string($class)) {
            return false;
        }
        $resource = $this->resources->get($class);

        return $resource->parentResource() === null && $resource->lens() === null && $this->access->admitsGuest($resource, $ability);
    }

    /** A request that no page follows, or that a page sends by itself, keeps the page open. */
    public static function refuse(Request $request, string $login): Response
    {
        if ($request->expectsJson() || SessionUse::isReload($request)) {
            return response()->json(['message' => 'Unauthenticated.'], HttpResponse::HTTP_UNAUTHORIZED);
        }
        $asked = redirect()->guest(route($login));

        // The host's login page is none of the panel's, so the browser leaves the panel for it.
        return $login === 'login' ? Inertia::location($asked) : $asked;
    }
}
