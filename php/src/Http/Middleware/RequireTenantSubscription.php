<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\MorphKey;
use Halogen\Http\Catalog;
use Halogen\Http\SessionUse;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Schema\Status;
use Halogen\Table\SelectFilter;
use Halogen\Tenancy\BillingProvider;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Tenant;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Symfony\Component\HttpFoundation\Response;

/**
 * Leads the users of a tenant that hasn't paid from what needs a subscription to its billing page.
 *
 * @internal
 */
final readonly class RequireTenantSubscription
{
    public function __construct(private PanelDefinition $panel, private PanelResources $resources, private RelationManagers $managers, private CurrentTenant $current, private Container $container) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $tenant = $this->current->get();
        abort_if($tenant === null || $this->panel->tenancy->billing === null, Response::HTTP_NOT_FOUND);
        /** @var BillingProvider<Model&Tenant> $provider */
        $provider = $this->container->make($this->panel->tenancy->billing);
        if (! $this->isRequired($request) || $provider->isSubscribed($tenant)) {
            return $next($request);
        }
        $message = Catalog::current()->message('tenancy.billing.unsubscribed', ['tenant' => $tenant->tenantName()]);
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
        $panel = $this->panel->tenancy->requiresSubscription;
        if (! is_string($class)) {
            return $panel;
        }
        $resource = $this->resources->get($class);

        return array_any($this->reached($resource, $request), fn (Resource $reached): bool => $reached->requiresTenantSubscription() ?? $panel);
    }

    /**
     * What the request reads: the resource, those above it, the one that a relation relates and those that a field chooses from.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<\Halogen\Resource<Model>>
     */
    private function reached(Resource $resource, Request $request): array
    {
        $reached = [$resource, $resource->parentResource()];
        $relation = $request->route('relation');
        if (is_string($relation)) {
            foreach ($this->managers->of($resource) as $manager) {
                if ($manager->name === $relation) {
                    $reached[] = $this->resources->ofModel($manager->related());
                }
            }
        }
        if ($request->route('field') !== null || $request->route('filter') !== null) {
            $chosen = [...$resource->resolveForm()->fields, ...$resource->resolveTable()->filters];
            foreach ($chosen as $item) {
                $offers = match (true) {
                    $item instanceof MorphKey => array_values($item->types),
                    $item instanceof ChoosesRecords => [$item->relatedRecords()],
                    $item instanceof SelectFilter => [$item->offeredRecords()],
                    default => [],
                };
                foreach (array_filter($offers) as $offered) {
                    $reached[] = $this->resources->ofModel($offered->model);
                }
            }
        }

        return array_values(array_filter($reached));
    }
}
