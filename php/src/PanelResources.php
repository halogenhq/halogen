<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Accounts\AccountProblems;
use Halogen\Accounts\AccountResource;
use Halogen\Accounts\MultiFactorAuthenticationProvider;
use Halogen\ActivityLog\ActivityProblems;
use Halogen\GlobalSearch\PaletteProblems;
use Halogen\Http\AssetModules;
use Halogen\Http\PageResource;
use Halogen\Http\PanelActionsPage;
use Halogen\Http\PanelStylesheets;
use Halogen\Http\RenderHooks;
use Halogen\I18n\Catalogs;
use Halogen\Navigation\NavigationProblems;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\RelationManagers;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Transfers\TransferProblems;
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
    private const array RESERVED = ['broadcasting', 'confirm-password', 'database-notifications', 'forgot-password', 'global-search', 'lang', 'login', 'logout', 'multi-factor-authentication', 'password', 'queued-runs', 'register', 'reset-password', 'uploads', 'user-menu', 'verify-email'];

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
        TransferProblems $transfers,
        ActivityProblems $activity,
    ) {
        $this->resources = self::build($panel, $container);
        if (config()->boolean('app.debug')) {
            $modules = new AssetModules($panel);
            $declarations->check([...$this->resources, ...AccountResource::of($panel, $container)], $panel->tenant, [...AccountProblems::of($panel), ...PaletteProblems::of($panel, $container), ...$catalogs->problems($panel), ...NavigationProblems::of($panel, $this->resources), ...$modules->problems(), ...(new PanelStylesheets($panel))->problems(), ...RenderHooks::problems($panel, $modules), ...$transfers->declared($panel, $this->resources), ...$activity->declared($panel, $this->resources)], $modules, $panel->filesDisk, $panel->notifications->isStored);
        }
    }

    /** @return array<class-string, \Halogen\Resource<Model>> The resources, then the pages. */
    public static function build(PanelDefinition $panel, Container $container): array
    {
        /** @var array<class-string, \Halogen\Resource<Model>> $resources */
        $resources = [];
        $slugs = array_fill_keys(self::RESERVED, 'the panel');
        if ($panel->activityLog?->ability !== null) {
            $slugs['activity'] = 'the panel';
        }
        foreach ($panel->resources as $class) {
            /** @var \Halogen\Resource<Model> $resource */
            $resource = $container->make($class);
            $resources[$class] = $resource;
        }
        $hasHome = false;
        foreach (array_filter([...$panel->pages, $panel->accounts->profile]) as $class) {
            /** @var PanelPage $page */
            $page = $container->make($class);
            $isHome = $page instanceof Dashboard && $page->isHome();
            $hasHome = $hasHome || $isHome;
            $resources[$class] = new PageResource($page, $isHome ? $panel->widgets : []);
        }
        if ($panel->widgets !== [] && ! $hasHome) {
            throw new LogicException("The [{$panel->id}] panel has widgets() and no home to show them on. Add a Dashboard whose slug() is empty to its pages().");
        }
        foreach ($resources as $class => $resource) {
            $cluster = ($resource instanceof PageResource ? $resource->page : $resource)->cluster();
            if ($cluster !== null) {
                self::requireKebab(Cluster::of($cluster)->slug(), $cluster);
                self::claim($slugs, Cluster::of($cluster)->slug(), $cluster);
            }
            if ($resource instanceof PageResource && $resource->page instanceof Dashboard && $resource->page->isHome()) {
                if ($cluster !== null) {
                    throw new LogicException("{$class} is the panel's home, which joins no cluster. Give it a `slug()`.");
                }
                foreach (['', 'actions', 'fields'] as $slug) {
                    self::claim($slugs, $slug, $class);
                }

                continue;
            }
            self::requireKebab($resource->slug(), $class);
            self::claim($slugs, $resource->path(), $class);
        }
        $actions = $panel->navigation->menuActions();
        if ($actions !== []) {
            $resources[PanelActionsPage::class] = new PageResource(new PanelActionsPage('user-menu', $panel->access, $actions));
        }
        foreach ($panel->accounts->multiFactor->order ?? [] as $factor) {
            if (is_a($factor, MultiFactorAuthenticationProvider::class, true)) {
                /** @var MultiFactorAuthenticationProvider $provider */
                $provider = $container->make($factor);
                $resources[$factor] = new PageResource(new PanelActionsPage("multi-factor-authentication/{$provider->id()}", $panel->access, $provider->actions()));
            }
        }

        return $resources;
    }

    /** @param array<string, string> $slugs What has each. */
    private static function claim(array &$slugs, string $slug, string $class): void
    {
        if (($slugs[$slug] ?? $class) !== $class) {
            throw new LogicException("{$class} has the slug [{$slug}], which {$slugs[$slug]} has. Give it a `slug()` of its own.");
        }
        $slugs[$slug] = $class;
    }

    private static function requireKebab(string $slug, string $class): void
    {
        if (preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', $slug) !== 1) {
            throw new LogicException("The slug [{$slug}] of {$class} isn't in kebab case.");
        }
    }

    /** @return array<class-string, \Halogen\Resource<Model>> */
    public function all(): array
    {
        return array_filter($this->resources, fn (Resource $resource): bool => ! $resource instanceof PageResource);
    }

    /** @return array<class-string, PageResource> */
    public function pages(): array
    {
        return array_filter($this->resources, fn (Resource $resource): bool => $resource instanceof PageResource && ! $resource->page instanceof PanelActionsPage);
    }

    /** @return array<class-string, PageResource> What holds the panel's own actions, such as the user menu's. */
    public function menus(): array
    {
        return array_filter($this->resources, fn (Resource $resource): bool => $resource instanceof PageResource && $resource->isPanelsOwn());
    }

    /** @return \Halogen\Resource<Model> */
    public function get(string $class): Resource
    {
        return $this->resources[$class] ?? $this->managed[$class] ?? throw new LogicException("The [{$this->panel->id}] panel has no resource or page {$class}.");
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

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $query
     */
    public function url(Resource $resource, string $verb, ?Model $record = null, array $query = [], bool $isAbsolute = false): string
    {
        if ($resource instanceof ManagedResource) {
            $verb = $resource->registered->isPage ? "relation.{$resource->registered->slug()}" : ($resource->ability === 'view' ? 'show' : 'edit');

            return $this->url($resource->holder, $verb, $resource->owner, isAbsolute: $isAbsolute);
        }
        $key = $record?->getRouteKey();
        // A simple resource's list opens the modal that its query names.
        [$verb, $parameters] = match (true) {
            $resource instanceof PageResource => [$verb, []],
            $resource->isSimple() && $verb === 'create' => ['index', ['create' => 1]],
            $resource->isSimple() && $verb === 'edit' => ['index', ['edit' => $key]],
            default => [$verb, $key === null ? [] : ['record' => $key]],
        };
        $isMenu = $resource instanceof PageResource && $resource->page instanceof PanelActionsPage;
        if ($isMenu && $this->panel->tenant !== null && $this->tenant->get() === null) {
            return $this->panel->url();
        }

        $isHome = $verb === 'index' && $resource->path() === '';

        return $this->route($isMenu || $isHome ? 'dashboard' : self::routeName($resource).".{$verb}", [...$query, ...$parameters], $isAbsolute);
    }

    public function clusterUrl(Cluster $cluster): string
    {
        return $this->route($cluster->slug());
    }

    /** @param \Halogen\Resource<Model> $resource */
    public static function routeName(Resource $resource): string
    {
        return $resource->path() === '' ? 'dashboard' : str_replace('/', '.', $resource->path());
    }

    /** @param array<string, mixed> $parameters */
    private function route(string $name, array $parameters = [], bool $isAbsolute = false): string
    {
        $tenant = $this->tenant->get();

        return route("halogen.{$this->panel->id}.{$name}", [...($tenant === null ? [] : ['tenant' => $tenant->getRouteKey()]), ...$parameters], $isAbsolute);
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
