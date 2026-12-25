<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Tenancy\CurrentTenant;
use Illuminate\Container\Attributes\Scoped;

/**
 * The team that the application chose with `setPermissionsTeamId()`, for the request or the job that chose it. A choice made
 * before the panel knew the request's tenant, as by a middleware, gives way to that tenant.
 *
 * @internal
 */
#[Scoped]
final class ChosenTeam
{
    private int|string|null $team = null;

    private int|string|null $under = null;

    public function __construct(private readonly CurrentTenant $tenant) {}

    public function choose(int|string|null $team): void
    {
        $this->team = $team;
        $this->under = $this->tenantKey();
    }

    public function key(): int|string|null
    {
        $tenant = $this->tenantKey();

        return $this->team === null || $this->under !== $tenant ? $tenant ?? $this->team : $this->team;
    }

    private function tenantKey(): int|string|null
    {
        $key = $this->tenant->get()?->getKey();

        return is_int($key) || is_string($key) ? $key : null;
    }
}
