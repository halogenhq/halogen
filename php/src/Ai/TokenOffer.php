<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Http\Catalog;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\AiScope;
use Halogen\Schema\AiTenantOption;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Membership;
use Halogen\Tenancy\Tenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;

/**
 * What a user may grant a program of theirs: the resources that they reach among the open ones, and the scopes that their
 * policies leave them a use for. Every server of the panel counts, unless the program asks for one.
 *
 * @internal
 */
final class TokenOffer
{
    public const int DEFAULT_LIFETIME = 30;

    private const array LIFETIMES = [7, 30, 90];

    // The latest records whose policy may let the user write or run what it doesn't let them create.
    private const int PROBED = 100;

    /** @var list<Server> */
    private readonly array $servers;

    /** @var array<string, \Halogen\Resource<Model>> By slug. */
    private array $resources = [];

    /** @var list<AiScope> */
    private array $scopes = [];

    /** @var array<string, Model&Tenant> By key. */
    private array $tenants = [];

    public function __construct(private readonly PanelDefinition $panel, PanelResources $resources, private readonly ResourceAccess $access, private readonly ResourceActions $actions, private readonly CurrentTenant $tenant, private readonly Membership $membership, ?Server $server = null)
    {
        $this->servers = $server === null ? $panel->programs->servers() : [$server];
        $user = Auth::user();
        if ($user === null) {
            return;
        }
        if ($panel->tenant !== null) {
            foreach ($membership->tenants($user) as $one) {
                $this->tenants[Grant::tenantKey($one)] = $one;
            }
        }
        $undecided = [];
        foreach ($resources->programs(...$this->servers) as $resource) {
            $opened = $this->opened($resource);
            if ($opened === [] || ! $access->allows($resource, 'viewAny')) {
                continue;
            }
            $this->resources[$resource->slug()] = $resource;
            $scopes = array_values(array_unique(array_merge(...array_map(fn (ProgramAccess $one): array => $one->scopes(), $opened)), SORT_REGULAR));
            if (in_array(AiScope::Read, $scopes, true)) {
                $this->offer(AiScope::Read);
            }
            $onRecords = array_values(array_filter($scopes, fn (AiScope $scope): bool => $scope !== AiScope::Read));
            if ($onRecords === []) {
                continue;
            }
            // The records that they have yet to create are theirs to work on.
            $access->allows($resource, 'create') ? $this->offer(...$onRecords) : $undecided[] = [$resource, $onRecords];
        }
        $this->probe($user, $undecided);
    }

    /** @return array<string, \Halogen\Resource<Model>> By slug. */
    public function resources(): array
    {
        return $this->resources;
    }

    /** @return list<AiScope> */
    public function scopes(): array
    {
        return array_values(array_filter(AiScope::cases(), fn (AiScope $scope): bool => in_array($scope, $this->scopes, true)));
    }

    /** @return array<string, Model&Tenant> By key. */
    public function tenants(): array
    {
        return $this->tenants;
    }

    /** @return list<AiTenantOption> */
    public function tenantOptions(): array
    {
        return array_map(fn (Model&Tenant $tenant): AiTenantOption => new AiTenantOption($tenant->tenantName(), Grant::tenantKey($tenant)), array_values($this->tenants));
    }

    /** @return non-empty-list<int> In days. */
    public function lifetimes(): array
    {
        $longest = $this->panel->programs->maxTokenLifetime;

        return array_values(array_filter(self::LIFETIMES, fn (int $days): bool => $days <= $longest)) ?: [$longest];
    }

    /**
     * The grant that the user chose. A forged request may name what the offer doesn't.
     *
     * @param  list<string>  $scopes
     * @param  list<string>  $resources
     * @param  list<string>  $tenants
     *
     * @throws ValidationException
     */
    public function grant(array $scopes, array $resources, array $tenants): Grant
    {
        if ($scopes === []) {
            throw self::refusal('scopes', 'scopes_required');
        }
        $chosen = array_values(array_filter(array_map(AiScope::tryFrom(...), $scopes)));
        if (count($chosen) !== count($scopes) || array_any($chosen, fn (AiScope $scope): bool => ! in_array($scope, $this->scopes, true))) {
            throw self::refusal('scopes', 'invalid_scopes');
        }
        $grant = Grant::make(...$chosen);
        if ($tenants !== []) {
            $grant = array_diff($tenants, array_map(strval(...), array_keys($this->tenants))) === []
                ? $grant->onlyTenants(array_map(fn (string $key): Model => $this->tenants[$key], $tenants))
                : throw self::refusal('tenants', 'invalid_tenants');
        }
        if ($resources === []) {
            return $grant;
        }

        return array_diff($resources, array_keys($this->resources)) === [] ? $grant->only($resources) : throw self::refusal('resources', 'invalid_resources');
    }

    /** @throws ValidationException */
    public function lifetime(mixed $days): int
    {
        return is_int($days) && in_array($days, $this->lifetimes(), true) ? $days : throw self::refusal('expiresInDays', 'invalid_expiry');
    }

    /**
     * What it opens to each of the offer's servers.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<ProgramAccess>
     */
    private function opened(Resource $resource): array
    {
        return array_values(array_filter(
            array_map(fn (Server $server): ProgramAccess => $server->access($resource), $this->servers),
            fn (ProgramAccess $access): bool => $access->isOpen(),
        ));
    }

    private function offer(AiScope ...$scopes): void
    {
        array_push($this->scopes, ...$scopes);
    }

    /**
     * Adds the scopes that the policies let the user use on a record of one of their tenants, or of a panel without any.
     *
     * @param  list<array{\Halogen\Resource<Model>, list<AiScope>}>  $undecided
     */
    private function probe(Authenticatable $user, array $undecided): void
    {
        $here = $this->tenant->get();
        try {
            foreach ($this->panel->tenant === null ? [null] : $this->tenants as $tenant) {
                if ($tenant !== null && $this->membership->find($user, (string) self::routeKey($tenant)) === null) {
                    continue;
                }
                $this->tenant->set($tenant);
                foreach ($undecided as [$resource, $scopes]) {
                    $left = array_values(array_filter($scopes, fn (AiScope $scope): bool => ! in_array($scope, $this->scopes, true)));
                    if ($left !== []) {
                        $this->offer(...$this->usable($resource, $left));
                    }
                }
            }
        } finally {
            $this->tenant->set($here);
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<AiScope>  $scopes
     * @return list<AiScope>
     */
    private function usable(Resource $resource, array $scopes): array
    {
        $records = $resource->scopedQuery()->latest($resource->scopedQuery()->getModel()->getQualifiedKeyName())->limit(self::PROBED)->get();
        $access = $this->opened($resource);

        return array_values(array_filter($scopes, fn (AiScope $scope): bool => $records->contains(fn (Model $record): bool => match ($scope) {
            AiScope::Read => true,
            AiScope::Write => $this->access->allows($resource, 'update', $record),
            AiScope::Delete => $this->access->allows($resource, 'delete', $record),
            AiScope::Actions => array_any($access, fn (ProgramAccess $one): bool => array_any(
                $one->actions,
                function (string $class) use ($resource, $record): bool {
                    $action = $this->actions->opened($resource, $class);

                    return $action !== null && $this->access->answers($resource, $action, $action->isOnRecords() ? $record : null)->allowed();
                },
            )),
        })));
    }

    private static function routeKey(Model $tenant): string
    {
        $key = $tenant->getRouteKey();

        return is_scalar($key) ? (string) $key : '';
    }

    private static function refusal(string $field, string $message): ValidationException
    {
        return ValidationException::withMessages([$field => Catalog::current()->message("ai.tokens.{$message}")]);
    }
}
