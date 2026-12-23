<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\I18n\Catalogs;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\RelationManagers;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * The resources of the panel that serves the request.
 *
 * @internal
 */
#[Scoped]
final class PanelResources
{
    // The panel's own pages.
    private const array RESERVED = ['lang', 'login', 'logout', 'uploads'];

    /** @var array<class-string, \Halogen\Resource<Model>> */
    private readonly array $resources;

    /** @var array<string, ManagedResource> */
    private array $managed = [];

    public function __construct(
        private readonly PanelDefinition $panel,
        private readonly CurrentTenant $tenant,
        private readonly RelationManagers $managers,
        Container $container,
        Declarations $declarations,
        Catalogs $catalogs,
    ) {
        $this->resources = self::build($panel, $container);
        if (config()->boolean('app.debug')) {
            $declarations->check($this->resources, $panel->tenant, $catalogs->problems($panel), $panel->filesDisk);
        }
    }

    /** @return array<class-string, \Halogen\Resource<Model>> */
    public static function build(PanelDefinition $panel, Container $container): array
    {
        $resources = [];
        $slugs = array_fill_keys(self::RESERVED, 'the panel');
        foreach ($panel->resources as $class) {
            /** @var \Halogen\Resource<Model> $resource */
            $resource = $container->make($class);
            $slug = $resource->slug();
            if (preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', $slug) !== 1) {
                throw new LogicException("The slug [{$slug}] of {$class} isn't in kebab case.");
            }
            if (isset($slugs[$slug])) {
                throw new LogicException("{$class} has the slug [{$slug}], which {$slugs[$slug]} has. Give it a `slug()` of its own.");
            }
            $slugs[$slug] = $class;
            $resources[$class] = $resource;
        }

        return $resources;
    }

    /** @return array<class-string, \Halogen\Resource<Model>> */
    public function all(): array
    {
        return $this->resources;
    }

    /** @return \Halogen\Resource<Model> */
    public function get(string $class): Resource
    {
        return $this->resources[$class] ?? $this->managed[$class] ?? throw new LogicException("The [{$this->panel->id}] panel has no resource {$class}.");
    }

    /** Lets `get()` find the resource under the name that it answers, for the rest of the request. */
    public function manage(ManagedResource $resource): string
    {
        $name = $resource->holder::class."@{$resource->registered->name}";
        $this->managed[$name] = $resource;

        return $name;
    }

    /**
     * @param  class-string<Model>  $model
     * @return \Halogen\Resource<Model>|null
     */
    public function ofModel(string $model): ?Resource
    {
        return array_find($this->resources, fn (Resource $resource): bool => $resource->model() === $model);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function url(Resource $resource, string $verb, ?Model $record = null, bool $isAbsolute = false): string
    {
        if ($resource instanceof ManagedResource) {
            $verb = $resource->registered->isPage ? "relation.{$resource->registered->slug()}" : ($resource->ability === 'view' ? 'show' : 'edit');

            return $this->url($resource->holder, $verb, $resource->owner, $isAbsolute);
        }
        $key = $record?->getRouteKey();
        // A simple resource's list opens the modal that its query names.
        [$verb, $parameters] = match (true) {
            $resource->isSimple() && $verb === 'create' => ['index', ['create' => 1]],
            $resource->isSimple() && $verb === 'edit' => ['index', ['edit' => $key]],
            default => [$verb, $key === null ? [] : ['record' => $key]],
        };
        $tenant = $this->tenant->get();

        return route(
            "halogen.{$this->panel->id}.{$resource->slug()}.{$verb}",
            [...($tenant === null ? [] : ['tenant' => $tenant->getRouteKey()]), ...$parameters],
            absolute: $isAbsolute,
        );
    }

    /**
     * @param  class-string<\Halogen\Resource<*>>  $resource
     * @param  class-string<RelationManager<*, *>>  $manager
     */
    public function relationUrl(string $resource, Model $record, string $manager): string
    {
        $holder = $this->get($resource);

        return $this->url($holder, "relation.{$this->managers->page($holder, $manager)->slug()}", $record, isAbsolute: true);
    }
}
