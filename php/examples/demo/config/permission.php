<?php

declare(strict_types=1);

use Halogen\Permissions\TenantTeamResolver;

return [
    // A title is a team, so a member has their roles in each.
    'teams' => true,
    'team_resolver' => TenantTeamResolver::class,
];
