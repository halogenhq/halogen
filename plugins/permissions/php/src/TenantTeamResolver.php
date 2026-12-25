<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Illuminate\Database\Eloquent\Model;
use Spatie\Permission\Contracts\PermissionsTeamResolver;

/**
 * Makes the tenant of the panel's request the team that Spatie reads. Name it in `config/permission.php`, as
 * `'team_resolver' => TenantTeamResolver::class`. Outside a tenant the team is the one that the application chooses.
 */
final class TenantTeamResolver implements PermissionsTeamResolver
{
    public function getPermissionsTeamId(): int|string|null
    {
        return app(ChosenTeam::class)->key();
    }

    /** @param int|string|Model|null $id */
    public function setPermissionsTeamId($id): void
    {
        $key = $id instanceof Model ? $id->getKey() : $id;
        app(ChosenTeam::class)->choose(is_int($key) || is_string($key) ? $key : null);
    }
}
