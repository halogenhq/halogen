<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Ai\Grant;
use Halogen\Ai\Server;
use Halogen\Http\Catalog;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

/**
 * A URL at which a user may ask for a token: a server, at the panel's URL or under one of the user's tenants.
 *
 * @internal
 */
final readonly class Door
{
    public function __construct(public string $url, public Server $server, public (Model&Tenant)|null $tenant) {}

    public function label(): string
    {
        return Catalog::current()->message($this->server->label($this->tenant !== null), $this->tenant === null ? [] : ['tenant' => $this->tenant->tenantName()]);
    }

    /** A code for a tenant's URL works in that tenant alone, whatever the consent lets the client do elsewhere. */
    public function narrow(Grant $grant): Grant
    {
        return $this->tenant === null ? $grant : $grant->inTenants([Grant::tenantKey($this->tenant)]);
    }

    /** Under a tenant that the consent leaves out, the page asks again. */
    public function isReachedBy(Grant $consent): bool
    {
        return $this->tenant === null || $consent->worksIn($this->tenant);
    }
}
