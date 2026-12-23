<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\SessionUse;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Schema\Status;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Subscription;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Symfony\Component\HttpFoundation\Response;

/**
 * Leads the users of a tenant that hasn't paid from a page that needs a subscription to its billing page. What a page offers
 * of another resource asks `ResourceAccess::shares()`.
 *
 * @internal
 */
final readonly class RequireTenantSubscription
{
    public function __construct(private PanelDefinition $panel, private PanelResources $resources, private RelationManagers $managers, private CurrentTenant $current, private Subscription $subscription) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $tenant = $this->current->get();
        abort_if($tenant === null || $this->panel->tenancy->billing === null, Response::HTTP_NOT_FOUND);
        if (! $this->isRequired($request) || $this->subscription->isActive()) {
            return $next($request);
        }
        $message = $this->subscription->refusal();
        if (SessionUse::isReload($request)) {
            // The toast would be lost in it.
            return Inertia::location($request->fullUrl());
        }
        abort_if($request->expectsJson() || SessionUse::isReadOnly($request), Response::HTTP_PAYMENT_REQUIRED, $message);
        Notification::make($message)->status(Status::Warning)->send();

        return redirect($this->panel->tenantUrl($tenant, $this->panel->tenancy->billingSlug), Response::HTTP_SEE_OTHER);
    }

    private function isRequired(Request $request): bool
    {
        $class = $request->route('resource');
        if (! is_string($class)) {
            return $this->panel->tenancy->requiresSubscription;
        }
        $resource = $this->resources->get($class);

        $manager = array_find($this->managers->of($resource), fn (RegisteredManager $one): bool => $one->name === $request->route('relation'));

        return array_any(array_filter([$resource, $manager === null ? null : $this->resources->ofModel($manager->related())]), $this->subscription->requires(...));
    }
}
