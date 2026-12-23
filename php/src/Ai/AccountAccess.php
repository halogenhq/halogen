<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Ai\OAuth\AuthorizationServer;
use Halogen\Ai\OAuth\Consent;
use Halogen\Ai\OAuth\UserKey;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\AccessTokenItem;
use Halogen\Schema\AiAccessState;
use Halogen\Schema\AiClientItem;
use Halogen\Schema\AiClientServer;
use Halogen\Schema\AiGrantSummary;
use Halogen\Schema\AiResourceOption;
use Halogen\Schema\AiScope;
use Halogen\Schema\NewAccessTokenOptions;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Membership;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/**
 * The tokens and the connected apps of a user, on their own profile and on the View page that an admin opens of them.
 *
 * @internal
 */
final readonly class AccountAccess
{
    public function __construct(private PanelDefinition $panel, private AccessTokens $tokens, private AuthorizationServer $clients, private Membership $membership, private CurrentTenant $tenant, private PanelResources $resources, private PasswordConfirmation $confirmation) {}

    public function own(Authenticatable&Model $user, TokenOffer $offer): AiAccessState
    {
        $tenant = $this->tenant->get();

        return $this->state($user, $tenant === null ? $this->panel->url() : $this->panel->tenantUrl($tenant), $offer);
    }

    /** Where the user's AI clients find the panel, in the tenant that they are in. */
    public function mcpUrl(): string|Absent
    {
        $tenant = $this->tenant->get();

        return match (true) {
            $this->panel->programs->mcp === null => Absent::Property,
            $tenant === null => $this->panel->serverUrl('mcp'),
            default => $this->panel->tenantServerUrl($tenant, 'mcp'),
        };
    }

    /** @param string $page The URL of the user's View page. */
    public function ofRecord(Authenticatable&Model $user, string $page): AiAccessState
    {
        return $this->state($user, $page, null);
    }

    public function token(AccessToken $token, Authenticatable $user): AccessTokenItem
    {
        return new AccessTokenItem(
            createdAt: $token->created_at->toJSON(),
            expiresAt: $token->expires_at->toJSON(),
            grant: $this->summary(Grant::parse($token->abilities, $token->tenants), $this->tenants($user)),
            id: $token->id,
            isExpired: $token->expires_at->isPast(),
            name: $token->name,
            lastUsedAt: $token->last_used_at?->toJSON() ?? Absent::Property,
        );
    }

    private function state(Authenticatable&Model $user, string $at, ?TokenOffer $offer): AiAccessState
    {
        $programs = $this->panel->programs;

        return new AiAccessState(
            clients: $programs->oauth === null ? [] : $this->clients($this->clients->connections(UserKey::of($user)), $this->tenants($user)),
            isOwn: $offer !== null,
            tokens: $programs->hasTokens ? array_values($this->tokens->of($this->panel->id, $user)->get()->map(fn (AccessToken $token): AccessTokenItem => $this->token($token, $user))->all()) : [],
            clientsUrl: $programs->oauth === null ? Absent::Property : "{$at}/ai-clients",
            mcpUrl: $offer === null ? Absent::Property : $this->mcpUrl(),
            newToken: $offer === null || ! $programs->hasTokens ? Absent::Property : $this->options($offer),
            tokensUrl: $programs->hasTokens ? "{$at}/access-tokens" : Absent::Property,
        );
    }

    private function options(TokenOffer $offer): NewAccessTokenOptions
    {
        $lifetimes = $offer->lifetimes();

        return new NewAccessTokenOptions(
            confirmUrl: $this->confirmation->url(),
            defaultExpiresInDays: in_array(TokenOffer::DEFAULT_LIFETIME, $lifetimes, true) ? TokenOffer::DEFAULT_LIFETIME : max($lifetimes),
            expiresInDays: $lifetimes,
            resources: array_map(fn (Resource $resource): AiResourceOption => new AiResourceOption($resource->navigationLabel(), $resource->slug()), array_values($offer->resources())),
            scopes: array_map(fn (AiScope $scope): string => $scope->value, $offer->scopes()),
            tenants: $this->panel->tenant === null ? Absent::Property : $offer->tenantOptions(),
        );
    }

    /**
     * One for each client, in the order of its newest consent. It was connected when its earliest was given.
     *
     * @param  Collection<int, Consent>  $consents
     * @param  array<string, string>  $tenants
     * @return list<AiClientItem>
     */
    private function clients(Collection $consents, array $tenants): array
    {
        $items = [];
        foreach ($consents->groupBy('oauth_client_id') as $own) {
            $servers = [];
            foreach (Server::cases() as $server) {
                $consent = $own->firstWhere('server', $server);
                if ($consent !== null) {
                    $servers[] = new AiClientServer($this->summary($consent->grant(), $tenants), Catalog::current()->message($server->label(false)), $consent->issuer ?? Absent::Property);
                }
            }
            $first = $own->last();
            if ($first === null) {
                continue;
            }
            $client = $first->client;
            $items[] = new AiClientItem(
                connectedAt: $first->created_at->toJSON(),
                id: $client->id,
                name: $client->name,
                servers: $servers,
                host: $client->host() === '' ? Absent::Property : $client->host(),
                logoUrl: $client->logo_uri ?? Absent::Property,
            );
        }

        return $items;
    }

    /** @param array<string, string> $tenants The user's names of them, by key. */
    private function summary(?Grant $grant, array $tenants): AiGrantSummary
    {
        $labels = [];
        foreach ($this->resources->all() as $resource) {
            $labels[$resource->slug()] ??= $resource->navigationLabel();
        }

        return new AiGrantSummary(
            array_map(fn (AiScope $scope): string => $scope->value, $grant?->scopes() ?? []),
            // One that the panel lacks keeps its slug, and a tenant that the user left its key.
            $grant?->resources() === null ? Absent::Property : array_map(fn (string $slug): string => $labels[$slug] ?? $slug, $grant->resources()),
            $grant?->tenants === null ? Absent::Property : array_map(fn (string $key): string => $tenants[$key] ?? $key, $grant->tenants),
        );
    }

    /** @return array<string, string> */
    private function tenants(Authenticatable $user): array
    {
        $names = [];
        foreach ($this->panel->tenant === null ? [] : $this->membership->tenants($user) as $tenant) {
            $names[Grant::tenantKey($tenant)] = $tenant->tenantName();
        }

        return $names;
    }
}
