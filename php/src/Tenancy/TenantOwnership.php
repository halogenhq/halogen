<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use LogicException;

/**
 * Keeps a resource's reads and writes to the request's tenant. Without a tenant, a resource whose records belong to one
 * reaches nothing.
 *
 * @internal
 */
#[Scoped]
final readonly class TenantOwnership
{
    public function __construct(private CurrentTenant $current, private Container $container) {}

    /**
     * @template TModel of Model
     *
     * @param  Resource<*>  $resource
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public function scope(Resource $resource, Builder $query): Builder
    {
        if (! $this->keepsToTenant($resource)) {
            return $query;
        }
        $tenant = $this->current->get();
        if ($tenant === null) {
            return $query->whereRaw('1 = 0');
        }

        return self::keep($query, self::path($resource, $tenant::class, $this->container->make(PanelResources::class)->all()), $tenant);
    }

    /**
     * Keeps what a relation relates to a record that several tenants reach to the tenant's own. A record of one tenant
     * relates no other's.
     *
     * @param  Resource<*>  $resource  The record's.
     * @param  Builder<Model>  $related
     */
    public function scopeRelated(Resource $resource, Builder $related): void
    {
        $owner = $this->isOfOneTenant($resource) ? null : $this->container->make(PanelResources::class)->ofModel($related->getModel()::class);
        if ($owner !== null) {
            $this->scope($owner, $related);
        }
    }

    /**
     * Gives a new record to the tenant, whatever the request says.
     *
     * @param  Resource<*>  $resource
     */
    public function fill(Resource $resource, Model $record): void
    {
        $relation = $this->tenantsOf($resource, $record);
        if ($relation instanceof BelongsTo) {
            $relation->associate($this->current->get());
        }
    }

    /** @param Resource<*> $resource */
    public function attach(Resource $resource, Model $record): void
    {
        $relation = $this->tenantsOf($resource, $record);
        if ($relation instanceof BelongsToMany) {
            // A hook may have attached it.
            $relation->syncWithoutDetaching([$this->current->get()?->getKey()]);
        }
    }

    /**
     * Refuses a record that a hook, an observer or its parent gave to another tenant. The write's transaction rolls it back.
     *
     * @param  Resource<*>  $resource
     */
    public function check(Resource $resource, Model $record): void
    {
        if ($this->keepsToTenant($resource) && ! $this->scope($resource, $record->newQueryWithoutScopes())->whereKey($record->getKey())->exists()) {
            throw new AuthorizationException;
        }
    }

    /** @param Resource<*> $resource */
    public function keepsToTenant(Resource $resource): bool
    {
        if (! $resource->isScopedToTenant() || $resource->recordStore() !== null) {
            return false;
        }
        $panel = $this->container->bound(PanelDefinition::class) ? $this->container->make(PanelDefinition::class) : null;

        return match (true) {
            // Whether a nested record is a tenant's is up to the panel.
            $panel === null => $resource->resolveTenantOwnershipRelationship() !== null,
            // One that declares nothing goes on in a panel with tenants, where `path()` refuses it.
            default => $panel->tenant !== null || $resource->namesTenant(),
        };
    }

    /**
     * Whether no two tenants reach one of the resource's records. A store alone knows whose its records are.
     *
     * @param  Resource<*>  $resource
     */
    public function isOfOneTenant(Resource $resource): bool
    {
        $tenant = $this->current->get();
        if ($tenant === null || ! $this->keepsToTenant($resource)) {
            return false;
        }
        $record = new ($resource->model());
        foreach (self::path($resource, $tenant::class, $this->container->make(PanelResources::class)->all()) as $name) {
            $relation = $record->{$name}();
            if ($relation instanceof BelongsToMany) {
                return false;
            }
            /** @var BelongsTo<Model, Model> $relation */
            $record = $relation->getRelated();
        }

        return true;
    }

    /**
     * The relations that lead from a record to its tenant.
     *
     * @param  Resource<*>  $resource
     * @param  class-string<Model&Tenant>  $tenants
     * @param  iterable<Resource<*>>  $resources
     * @return non-empty-list<string>
     */
    public static function path(Resource $resource, string $tenants, iterable $resources): array
    {
        $path = $seen = [];
        do {
            if (in_array($resource, $seen, true)) {
                throw new LogicException('its records belong to parents that lead back to it. Name the tenant itself on one of them.');
            }
            $seen[] = $resource;
            $name = $resource->resolveTenantOwnershipRelationship()?->name()
                ?? throw new LogicException("it doesn't say whose its records are, in a panel with tenants. Name the relation with `tenantOwnershipRelationship()`, or return false from `isScopedToTenant()` to share them between the tenants.");
            $path[] = $name;
            $relation = (new ($resource->model()))->{$name}();
            if (! $relation instanceof BelongsTo && ! $relation instanceof BelongsToMany || $relation instanceof MorphTo) {
                throw new LogicException("its records belong to a tenant through {$name}(), which needs to be a BelongsTo, or a BelongsToMany to the tenants.");
            }
            $related = $relation->getRelated()::class;
            if ($related === $tenants) {
                return $path;
            }
            $resource = $relation instanceof BelongsTo ? self::ownerOf($related, $resources) : null;
        } while ($resource !== null);

        throw new LogicException("its records belong to a tenant through {$name}(), and no resource of the panel says which tenant owns a {$related}. Add its resource to the panel.");
    }

    /**
     * @param  class-string<Model>  $model
     * @param  iterable<Resource<*>>  $resources
     * @return Resource<*>|null
     */
    private static function ownerOf(string $model, iterable $resources): ?Resource
    {
        foreach ($resources as $resource) {
            if ($resource->model() === $model && $resource->isScopedToTenant() && $resource->resolveTenantOwnershipRelationship() !== null) {
                return $resource;
            }
        }

        return null;
    }

    /**
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<string>  $path
     * @return Builder<TModel>
     */
    private static function keep(Builder $query, array $path, Model $tenant): Builder
    {
        $relation = (string) array_shift($path);

        return match (true) {
            $path !== [] => $query->whereHas($relation, fn (Builder $parent) => self::keep($parent, $path, $tenant)),
            $query->getModel()->{$relation}() instanceof BelongsToMany => $query->whereAttachedTo($tenant, $relation),
            default => $query->whereBelongsTo($tenant, $relation),
        };
    }

    /**
     * The record's relation to the tenant itself, which a record that belongs to one through a parent lacks.
     *
     * @param  Resource<*>  $resource
     * @return BelongsTo<Model, Model>|BelongsToMany<Model, Model>|null
     */
    private function tenantsOf(Resource $resource, Model $record): BelongsTo|BelongsToMany|null
    {
        $name = $resource->isScopedToTenant() ? $resource->resolveTenantOwnershipRelationship()?->name() : null;
        $tenant = $this->current->get();
        if ($name === null || $tenant === null) {
            return null;
        }
        /** @var BelongsTo<Model, Model>|BelongsToMany<Model, Model> $relation */
        $relation = $record->{$name}();

        return $relation->getRelated()::class === $tenant::class ? $relation : null;
    }
}
