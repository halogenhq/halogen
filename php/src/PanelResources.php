<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Tenancy\CurrentTenant;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Builder;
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
    private const array RESERVED = ['lang', 'login', 'logout'];

    /** @var array<class-string, \Halogen\Resource<Model>> */
    private readonly array $resources;

    public function __construct(
        private readonly PanelDefinition $panel,
        private readonly CurrentTenant $tenant,
        Container $container,
        Declarations $declarations,
    ) {
        $this->resources = self::build($panel, $container);
        if (config()->boolean('app.debug')) {
            $declarations->check($this->resources, $panel->tenant);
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
        return $this->resources[$class] ?? throw new LogicException("The [{$this->panel->id}] panel has no resource {$class}.");
    }

    /**
     * @param  class-string<Model>  $model
     * @return \Halogen\Resource<Model>|null
     */
    public function ofModel(string $model): ?Resource
    {
        return array_find($this->resources, fn (Resource $resource): bool => $resource->model() === $model);
    }

    /**
     * The records of a related model that the user reaches, which its own resource says.
     *
     * @return Builder<Model>
     */
    public function recordsOf(Model $related): Builder
    {
        $resource = $this->ofModel($related::class);

        return match (true) {
            $resource !== null => $resource->scopedQuery(),
            $this->panel->tenant === null => $related->newQuery(),
            // Nothing says which tenant owns each.
            default => $related->newQuery()->whereRaw('1 = 0'),
        };
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function url(Resource $resource, string $verb, ?Model $record = null): string
    {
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
            absolute: false,
        );
    }
}
