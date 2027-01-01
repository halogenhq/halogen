<?php

declare(strict_types=1);

namespace Halogen\Relations;

use Halogen\PanelResources;
use Halogen\RelationGroup;
use Halogen\RelationManager;
use Halogen\Resource;
use Halogen\ResourceRelationManager;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;
use LogicException;

/**
 * The relation managers of each resource.
 *
 * @internal
 */
final readonly class RelationManagers
{
    public function __construct(private Container $container) {}

    /**
     * Those of the tabs, and those that have a page of their own.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return list<RegisteredManager>
     */
    public function of(Resource $resource): array
    {
        return [...$this->tabs($resource), ...$this->pages($resource)];
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @return list<RegisteredManager>
     */
    public function tabs(Resource $resource): array
    {
        $registered = [];
        foreach ($resource->relationManagers() as $item) {
            foreach ($item instanceof RelationGroup ? $item->managers : [$item] as $class) {
                $registered[] = $this->register($resource, $class, $item instanceof RelationGroup ? $item : null);
            }
        }

        return $registered;
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @return list<RegisteredManager>
     */
    public function pages(Resource $resource): array
    {
        $registered = [];
        foreach ($resource->recordSubNavigation() as $page) {
            if ($page->manager !== null) {
                $registered[] = $this->page($resource, $page->manager);
            }
        }

        return $registered;
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  class-string<RelationManager<*, *>>  $class
     */
    public function page(Resource $resource, string $class): RegisteredManager
    {
        return $this->register($resource, $class, isPage: true);
    }

    /**
     * The manager on one record of its resource. It asks nothing of what the user may do.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  \Halogen\Resource<Model>|null  $related  The one of the panel, unless the caller has it.
     */
    public function bind(Resource $resource, RegisteredManager $registered, Model $owner, string $ability, bool $isReadOnly = false, ?Resource $related = null): ManagedResource
    {
        $related ??= $this->container->make(PanelResources::class)->ofModel($registered->related())
            ?? throw new LogicException($registered->declaredClass()." relates records of {$registered->related()}, and the panel has no resource of them. Add one to the panel.");

        // The records of a nested resource have their pages under the owner that they belong to.
        $relation = $registered->of($owner);
        $isParent = $related->parentResource() !== null && $related->parentResource()::class === $resource::class
            && $relation instanceof HasMany && $relation->getForeignKeyName() === $related->parentLink()?->getForeignKeyName();

        return new ManagedResource($resource, $registered, $owner, $isParent ? $related->under($owner) : $related, $ability, $isReadOnly);
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  ResourceRelationManager|class-string  $class
     */
    private function register(Resource $resource, ResourceRelationManager|string $class, ?RelationGroup $group = null, bool $isPage = false): RegisteredManager
    {
        if ($class instanceof ResourceRelationManager) {
            /** @var \Halogen\Resource<Model> $nested */
            $nested = $this->container->make($class->resource);

            return new RegisteredManager(new NestedManager($nested, $class), $resource->model(), $group);
        }
        $manager = $this->container->make($class);
        if (! $manager instanceof RelationManager) {
            throw new LogicException("{$class} is no relation manager. Extend RelationManager.");
        }

        /** @var RelationManager<Model, Model> $manager */
        return new RegisteredManager($manager, $resource->model(), $group, $isPage);
    }
}
