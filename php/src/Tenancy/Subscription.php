<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Halogen\Http\Answers;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Resource;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\HttpException;

/**
 * What the tenant of the request may open by its subscription.
 *
 * @internal
 */
final readonly class Subscription
{
    public function __construct(private CurrentTenant $current, private Container $container, private Answers $answers) {}

    /**
     * Whether the tenant has to pay for the resource, or for the one that it is nested under.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function requires(Resource $resource): bool
    {
        $settings = $this->settings();

        return $settings?->billing !== null && array_any(
            array_filter([$resource, $resource->parentResource()]),
            fn (Resource $one): bool => $one->requiresTenantSubscription() ?? $settings->requiresSubscription,
        );
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function opens(Resource $resource): bool
    {
        return ! $this->requires($resource) || $this->isActive();
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     *
     * @throws HttpException
     */
    public function authorize(Resource $resource): void
    {
        if (! $this->opens($resource)) {
            throw new HttpException(Response::HTTP_PAYMENT_REQUIRED, $this->refusal());
        }
    }

    public function refusal(): string
    {
        return Catalog::current()->message('tenancy.billing.unsubscribed', ['tenant' => $this->current->get()?->tenantName() ?? '']);
    }

    public function isActive(): bool
    {
        $tenant = $this->current->get();
        $billing = $this->settings()?->billing;
        if ($tenant === null || $billing === null) {
            return false;
        }
        /** @var BillingProvider<Model&Tenant> $provider */
        $provider = $this->container->make($billing);

        return $this->answers->isSubscribed(fn (): bool => $provider->isSubscribed($tenant));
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

    // The boot check reads the resources outside a panel.
    private function settings(): ?TenantSettings
    {
        return $this->container->bound(PanelDefinition::class) ? $this->container->make(PanelDefinition::class)->tenancy : null;
    }
}
