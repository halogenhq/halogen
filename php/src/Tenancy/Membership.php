<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Halogen\Http\RecordQuery;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;
use LogicException;

/**
 * The tenants of a panel that a user may open.
 *
 * @internal
 */
final readonly class Membership
{
    public function __construct(private PanelDefinition $panel) {}

    /** Null for a tenant of others as for one that doesn't exist, which the user can't tell apart. */
    public function find(Authenticatable $user, string $key): (Model&Tenant)|null
    {
        $class = $this->panel->tenant ?? throw new LogicException("The [{$this->panel->id}] panel has no tenants.");
        $model = new $class;
        $column = $this->panel->tenancy->slugAttribute;
        $query = RecordQuery::whereKeyIs($model->newQuery(), $column ?? $model->getRouteKeyName(), $key);
        $tenant = ($column === null ? $model->resolveRouteBindingQuery($query, $key) : $query)->first();

        return $tenant instanceof $class && $this->panel->tenancy->hasAddress($tenant) && $this->member($user)->canAccessTenant($tenant) ? $tenant : null;
    }

    public function home(Authenticatable $user): (Model&Tenant)|null
    {
        $default = $user instanceof HasDefaultTenant ? $user->defaultTenant() : null;
        $tenant = $default !== null && $this->panel->tenancy->hasAddress($default) ? $default : $this->tenants($user)->first($this->panel->tenancy->hasAddress(...));

        return $tenant !== null && $this->member($user)->canAccessTenant($tenant) ? $tenant : null;
    }

    /** @return Collection<int, Model&Tenant> */
    public function tenants(Authenticatable $user): Collection
    {
        return $this->member($user)->panelTenants();
    }

    /** @return HasTenants<Model&Tenant> */
    private function member(Authenticatable $user): HasTenants
    {
        return $user instanceof HasTenants
            ? $user
            : throw new LogicException('The ['.$this->panel->id.'] panel has tenants, so '.$user::class.' needs to implement '.HasTenants::class.'.');
    }
}
