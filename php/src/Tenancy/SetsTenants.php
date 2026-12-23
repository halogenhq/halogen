<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\FormPage;
use Halogen\Navigation\MenuItem;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

/**
 * What a panel's builder says of its tenants.
 *
 * @internal
 */
trait SetsTenants
{
    /** @var class-string<Model&Tenant>|null */
    private ?string $tenant = null;

    private readonly TenantSettings $tenancy;

    /**
     * The model that the panel's users belong to and work under, such as a publication. The panel's pages answer under
     * `/{panel}/{tenant}`, and a tenant that the user doesn't belong to is a 404. The users' model implements
     * {@see HasTenants}.
     *
     *     ->tenant(Store::class, slugAttribute: fn (Columns $stores) => $stores->slug)
     *
     * @template TTenant of Model&Tenant
     *
     * @param  class-string<TTenant>  $model
     * @param  (Closure(Columns<TTenant>): Column<TTenant, int|string>)|null  $slugAttribute  The column that the URL has, in place of the model's route key.
     */
    public function tenant(string $model, ?Closure $slugAttribute = null): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->tenant = $model;
        $this->tenancy->slugAttribute = $slugAttribute === null ? null : $slugAttribute(new Columns($model))->name();

        return $this;
    }

    /** @param string $prefix The word before the tenant in the URL, as in `/admin/store/audio`. */
    public function tenantRoutePrefix(string $prefix): self
    {
        $this->tenancy->routePrefix = $this->segment(__FUNCTION__, $prefix);

        return $this;
    }

    /**
     * Answers each tenant on a host of its own, in place of a path. The panel's own pages, such as the login, stay on the
     * panel's `domain()`, or on that of `APP_URL`. A browser sends the host in lowercase, so a tenant whose key has a capital
     * has no address.
     *
     * @param  string  $domain  Such as `{tenant}.shop.example.com`, where `{tenant}` is the model's route key.
     */
    public function tenantDomain(string $domain): self
    {
        $labels = explode('.', $domain);
        if (count($labels) < 2 || count(array_keys($labels, '{tenant}', true)) !== 1 || ! array_all($labels, fn (string $label): bool => $label === '{tenant}' || TenantSettings::isHostLabel($label))) {
            throw new InvalidArgumentException("The tenants' domain [{$domain}] is no host with one label for the tenant, such as `{tenant}.example.com`.");
        }
        $this->needsTenants(__FUNCTION__);
        $this->tenancy->domain = $domain;

        return $this;
    }

    /** @param list<string> $middleware What runs once the panel knows the tenant and that the user belongs to it. */
    public function tenantMiddleware(array $middleware): self
    {
        $this->needsTenants(__FUNCTION__);
        $this->tenancy->middleware = [...$this->tenancy->middleware, ...$middleware];

        return $this;
    }

    /** @param list<MenuItem> $items Links and actions, which the tenant menu shows after the user's other tenants. */
    public function tenantMenuItems(array $items): self
    {
        $this->needsTenants(__FUNCTION__);
        $this->tenancy->menuItems = [...$this->tenancy->menuItems, ...$items];

        return $this;
    }

    /** Leaves the user's other tenants out of the tenant menu, which keeps its items. Their URLs still open. */
    public function withoutTenantSwitcher(): self
    {
        $this->needsTenants(__FUNCTION__);
        $this->tenancy->hasSwitcher = false;

        return $this;
    }

    public function withoutTenantMenu(): self
    {
        $this->needsTenants(__FUNCTION__);
        $this->tenancy->hasMenu = false;

        return $this;
    }

    /** @param class-string<FormPage<*>> $page Where a user opens a tenant, outside every tenant, such as at `/admin/new`. */
    public function tenantRegistration(string $page): self
    {
        $this->needsTenants(__FUNCTION__);
        $this->tenancy->registration = $page;

        return $this;
    }

    /** @param class-string<FormPage<*>> $page Where a user edits the open tenant. The tenant menu leads to it. */
    public function tenantProfile(string $page): self
    {
        $this->needsTenants(__FUNCTION__);
        $this->tenancy->profile = $page;

        return $this;
    }

    /** @param class-string<BillingProvider<*>> $provider Answers the billing page of the tenant menu. */
    public function tenantBillingProvider(string $provider): self
    {
        $this->needsTenants(__FUNCTION__);
        $this->tenancy->billing = $provider;

        return $this;
    }

    /** Where the billing page is under the tenant. `billing`, unless set. */
    public function tenantBillingRouteSlug(string $slug): self
    {
        $this->tenancy->billingSlug = $this->segment(__FUNCTION__, $slug);

        return $this;
    }

    /**
     * Keeps the panel to the tenants that the billing provider says have paid. The others are led to the billing page. A
     * resource and a page may say otherwise with their own `requiresTenantSubscription()`.
     */
    public function requiresTenantSubscription(): self
    {
        $this->needsTenants(__FUNCTION__);
        $this->tenancy->requiresSubscription = true;

        return $this;
    }

    private function segment(string $setter, string $segment): string
    {
        $this->needsTenants($setter);

        return preg_match('/^[A-Za-z0-9_-]+$/D', $segment) === 1
            ? $segment
            : throw new InvalidArgumentException("{$setter}(): [{$segment}] isn't one part of a URL, of letters, digits, `-` and `_`.");
    }

    private function needsTenants(string $setter): void
    {
        $this->plugins->hostSets($setter);
        $this->tenancy->sets[] = $setter;
    }
}
