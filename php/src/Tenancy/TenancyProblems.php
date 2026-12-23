<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Illuminate\Container\Attributes\Config;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Schema;

/**
 * What the boot check says of a panel's tenants.
 *
 * @internal
 */
final readonly class TenancyProblems
{
    /** @param  array<string, mixed>  $auth */
    public function __construct(private PanelDefinition $panel, private Container $container, #[Config('auth')] private array $auth) {}

    /** @return list<string> */
    public function problems(): array
    {
        $settings = $this->panel->tenancy;
        if ($this->panel->tenant === null) {
            return array_map(fn (string $setter): string => "{$setter}(): the [{$this->panel->id}] panel has no tenants. Name their model with `tenant()`.", array_values(array_unique($settings->sets)));
        }
        $tenant = new $this->panel->tenant;
        $problems = [];
        if ($settings->slugAttribute !== null && ! Schema::connection($tenant->getConnectionName())->hasColumn($tenant->getTable(), $settings->slugAttribute)) {
            $problems[] = "tenant(): the table [{$tenant->getTable()}] has no column [{$settings->slugAttribute}], which `slugAttribute` names.";
        }
        if ($settings->domain !== null) {
            foreach (['slugAttribute' => $settings->slugAttribute, 'tenantRoutePrefix()' => $settings->routePrefix] as $setter => $value) {
                if ($value !== null) {
                    $problems[] = "tenantDomain(): each tenant has a host, so {$setter} has no path to change. Remove it.";
                }
            }
        }
        $provider = data_get($this->auth, "guards.{$this->panel->guard}.provider");
        $user = is_string($provider) ? data_get($this->auth, "providers.{$provider}.model") : null;
        if (is_string($user) && ! is_a($user, HasTenants::class, true)) {
            $problems[] = "tenant(): {$user} doesn't implement ".HasTenants::class.'.';
        }
        if ($settings->billing === null) {
            $asking = $this->asking();
            if ($asking !== []) {
                $problems[] = implode(', ', $asking).' '.(count($asking) === 1 ? 'says' : 'say').' whether a tenant has to pay, and nothing knows whether it has. Add `tenantBillingProvider()`.';
            }
        }

        return $problems;
    }

    /** @return list<string> */
    private function asking(): array
    {
        $asking = $this->panel->tenancy->requiresSubscription ? ['requiresTenantSubscription()'] : [];
        foreach ([...$this->panel->resources, ...$this->panel->pages] as $class) {
            /** @var \Halogen\Resource<Model>|PanelPage $made */
            $made = $this->container->make($class);
            if ($made->requiresTenantSubscription() !== null) {
                $asking[] = "{$class}::requiresTenantSubscription()";
            }
        }

        return $asking;
    }
}
