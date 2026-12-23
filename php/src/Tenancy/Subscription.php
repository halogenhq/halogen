<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Halogen\PanelDefinition;
use Halogen\Resource;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;

/**
 * What the tenant of the request may open by its subscription.
 *
 * @internal
 */
final readonly class Subscription
{
    public function __construct(private PanelDefinition $panel, private CurrentTenant $current, private Container $container) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function requires(Resource $resource): bool
    {
        return $this->panel->tenancy->billing !== null && ($resource->requiresTenantSubscription() ?? $this->panel->tenancy->requiresSubscription);
    }

    public function isActive(): bool
    {
        $tenant = $this->current->get();
        if ($tenant === null || $this->panel->tenancy->billing === null) {
            return false;
        }
        /** @var BillingProvider<Model&Tenant> $provider */
        $provider = $this->container->make($this->panel->tenancy->billing);

        return $provider->isSubscribed($tenant);
    }

    /**
     * Those that the tenant may open, for a page that reads many.
     *
     * @template TKey of array-key
     * @template TResource of \Halogen\Resource<Model>
     *
     * @param  array<TKey, TResource>  $resources
     * @return array<TKey, TResource>
     */
    public function opened(array $resources): array
    {
        $required = array_filter($resources, $this->requires(...));

        return $required === [] || $this->isActive() ? $resources : array_diff_key($resources, $required);
    }
}
