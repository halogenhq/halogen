<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Halogen\Http\Answers;
use Halogen\Http\Catalog;
use Halogen\Http\Middleware\RequireTenantSubscription;
use Halogen\PanelDefinition;
use Halogen\Resource;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Route;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\HttpException;

/**
 * What the tenant of the request may open by its subscription.
 *
 * @internal
 */
#[Scoped]
final readonly class Subscription
{
    public function __construct(private CurrentTenant $current, private Container $container, private Answers $answers) {}

    /**
     * Whether the tenant has to pay for the resource, or for the one that it is nested under.
     *
     * @param  Resource<*>  $resource
     */
    public function requires(Resource $resource): bool
    {
        $settings = $this->settings();

        return $settings !== null && self::isPaid($settings, $resource);
    }

    /**
     * Whether some tenant would have to, for what describes the panel to every user.
     *
     * @param  Resource<*>  $resource
     */
    public static function isPaid(TenantSettings $settings, Resource $resource): bool
    {
        return $settings->billing !== null && array_any(
            array_filter([$resource, $resource->parentResource(), $resource->parentResource()?->parentResource()]),
            fn (Resource $one): bool => $one->requiresTenantSubscription() ?? $settings->requiresSubscription,
        );
    }

    /** @param Resource<*> $resource */
    public function opens(Resource $resource): bool
    {
        return ! $this->requires($resource) || $this->isActive();
    }

    /**
     * @param  Resource<*>  $resource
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

    // A page that opens before the tenant pays, such as its profile, offers all that its form asks for.
    private static function isOnOpenPage(): bool
    {
        return in_array(RequireTenantSubscription::class, Route::current()?->excludedMiddleware() ?? [], true);
    }

    // The boot check reads the resources outside a panel, and the registration's page is outside every tenant.
    private function settings(): ?TenantSettings
    {
        return $this->container->bound(PanelDefinition::class) && $this->current->get() !== null && ! self::isOnOpenPage() ? $this->container->make(PanelDefinition::class)->tenancy : null;
    }
}
