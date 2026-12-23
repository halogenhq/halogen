<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Schema\Absent;
use Halogen\Schema\AccessTokenItem;
use Halogen\Schema\AiGrantSummary;
use Halogen\Schema\AiScope;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

/** @internal */
final class TokenItems
{
    /** @param array<string, Model&Tenant> $tenants The user's, by key. */
    public static function item(AccessToken $token, array $tenants): AccessTokenItem
    {
        return new AccessTokenItem(
            createdAt: $token->created_at->toJSON(),
            expiresAt: $token->expires_at->toJSON(),
            grant: self::summary(Grant::parse($token->abilities, $token->tenants), $tenants),
            id: $token->id,
            isExpired: $token->expires_at->isPast(),
            name: $token->name,
            lastUsedAt: $token->last_used_at?->toJSON() ?? Absent::Property,
        );
    }

    /** @param array<string, Model&Tenant> $tenants */
    public static function summary(?Grant $grant, array $tenants): AiGrantSummary
    {
        // A tenant that the user left has no name to show, and the grant reaches it no more.
        $names = $grant?->tenants === null ? null : array_map(fn (Model&Tenant $tenant): string => $tenant->tenantName(), array_intersect_key($tenants, array_flip($grant->tenants)));

        return new AiGrantSummary(
            array_map(fn (AiScope $scope): string => $scope->value, $grant->scopes ?? []),
            $grant->resources ?? Absent::Property,
            $names === null ? Absent::Property : array_values($names),
        );
    }
}
