<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Accounts\MultiFactorAuthenticationProvider;
use Halogen\Action\Input;
use Halogen\Ai\Server;
use Halogen\Http\PageAddress;
use Halogen\Http\PageResource;
use Halogen\Http\Pages\ReadRecordPage;
use Halogen\Http\Pages\SavedRecordPage;
use Halogen\Http\PanelActionsPage;
use Halogen\Http\TenantMenuPage;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\RelationManagers;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Http\Request;
use LogicException;

/**
 * The resources of the panel that serves the request.
 *
 * @internal
 */
#[Scoped]
final class PanelResources
{
    /** The panel's own pages. */
    public const array RESERVED = ['access-tokens', 'ai-clients', 'api', 'assistant', 'auth', 'broadcasting', 'confirm-password', 'csp-reports', 'database-notifications', 'devices', 'email-change', 'forgot-password', 'global-search', 'idle', 'impersonation', 'lang', 'layout', 'locale', 'login', 'logout', 'mcp', 'multi-factor-authentication', 'oauth', 'password', 'queued-runs', 'ready', 'register', 'reset-password', 'saved-views', 'screens', 'tenant-menu', 'uploads', 'user-menu', 'verify-email'];

    /** @var array<class-string, \Halogen\Resource<Model>> */
    private readonly array $resources;

    /** @var array<string, \Halogen\Resource<Model>> Those that a URL keeps to one record's. */
    private array $bound = [];

    /** @var array<string, self> */
    private array $others = [];

    public function __construct(
        private readonly PanelDefinition $panel,
        private readonly CurrentTenant $tenant,
        private readonly RelationManagers $managers,
        Container $container,
        bool $checks = true,
    ) {
        $this->resources = self::build($panel, $container);
        if ($checks && config()->boolean('app.debug')) {
            $container->make(PanelChecks::class)->run($panel, $this->resources, served: self::served($container));
        }
    }

    /** The key of the resource that the request's route names. A test may count its queries, and has `assertPanelBoots()`. */
    private static function served(Container $container): ?string
    {
        $named = app()->runningUnitTests() ? null : $container->make(Request::class)->route('resource');

        return is_string($named) ? $named : null;
    }

    /** @return array<class-string, \Halogen\Resource<Model>> The resources, then the pages. */
    public static function build(PanelDefinition $panel, Container $container): array
    {
        /** @var array<class-string, \Halogen\Resource<Model>> $resources */
        $resources = [];
        $panel->plugins->bind($container, $container->make(Panels::class)->all());
        $slugs = array_fill_keys(self::RESERVED, 'the panel') + ($panel->tenancy->billing === null ? [] : [$panel->tenancy->billingSlug => "the tenants' billing"]);
        if ($panel->activityLog?->ability !== null) {
            $slugs['activity'] = 'the panel';
        }
        foreach ($panel->resources as $class) {
            /** @var \Halogen\Resource<Model> $resource */
            $resource = $container->make($class);
            $resources[$class] = $resource;
        }
        $hasHome = false;
        foreach (array_filter([...$panel->pages, $panel->accounts->profile, $panel->tenancy->registration, $panel->tenancy->profile]) as $class) {
            /** @var PanelPage $page */
            $page = $container->make($class);
            $isHome = $page instanceof Dashboard && $page->isHome();
            $hasHome = $hasHome || $isHome;
            $resources[$class] = new PageResource($page, $isHome ? $panel->widgets : []);
        }
        if ($hasHome && $panel->serving->homeUrl !== null) {
            throw new LogicException("The [{$panel->id}] panel has a home dashboard and a homeUrl(), which leads away from it. Keep one of them.");
        }
        if ($panel->needsHome && ! $hasHome) {
            throw new LogicException("The [{$panel->id}] panel has widgets() and no home to show them on. Add a Dashboard whose slug() is empty to its pages().");
        }
        foreach ($resources as $class => $resource) {
            self::nest($resource, $class, $resources);
        }
        foreach ($panel->resources as $class) {
            $resources[$class]->addUsing($panel->extensions->additions, isOfPlugin: isset($panel->plugins->resources[$class]));
        }
        foreach ($resources as $class => $resource) {
            foreach ($resource->resolveLenses() as $lens) {
                /** @var class-string $name As `get()` takes one. */
                $name = self::lensName($class, $lens->name);
                if (isset($resources[$name])) {
                    throw new LogicException("{$class}::lenses() names [{$lens->name}] twice.");
                }
                self::requireKebab($lens->name, "{$class}::lenses()");
                $resources[$name] = $resource->through($lens);
            }
            foreach ($resource->recordSubNavigation() as $item) {
                if ($item->own !== null) {
                    /** @var RecordPage<Model, Input> $page */
                    $page = $container->make($item->own);
                    $own = new PageResource($page instanceof RecordFormPage ? new SavedRecordPage($page) : new ReadRecordPage($page));
                    $own->nestIn($resource);
                    /** @var class-string $name As `get()` takes one. */
                    $name = PageResource::nameOf($class, $item->own);
                    $resources[$name] = $own;
                }
            }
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
            if ($resource instanceof PageResource && $resource->page instanceof CustomPage) {
                $problem = (new PageAddress($resource->slug()))->problem();
                if ($problem !== null) {
                    throw new LogicException("The slug [{$resource->slug()}] of {$class} {$problem}");
                }
            } else {
                self::requireKebab($resource->slug(), $class);
            }
            self::claim($slugs, self::listPath($resource), $class);
        }
        self::address($resources, $slugs);
        $actions = $panel->navigation->menuActions();
        if ($actions !== []) {
            $resources[PanelActionsPage::class] = new PageResource(new PanelActionsPage('user-menu', $panel->access, $actions));
        }
        $actions = $panel->tenancy->hasMenu ? $panel->tenancy->menuActions() : [];
        if ($actions !== []) {
            $resources[TenantMenuPage::class] = new PageResource(new TenantMenuPage('tenant-menu', $panel->access, $actions));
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

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     */
    private static function nest(Resource $resource, string $class, array $resources): void
    {
        $relation = $resource->resolveParentRelationship();
        if ($relation === null) {
            return;
        }
        /** @var string $kind What the host's model has, whatever its types promise. */
        $kind = $relation->relationType();
        if (! is_a($kind, BelongsTo::class, true) || is_a($kind, MorphTo::class, true)) {
            throw new LogicException("{$class} is nested through {$relation->name()}(), a ".class_basename($kind).'. Name a BelongsTo relation with `parentRelationship()`.');
        }
        $model = $resource->parentLink()?->getRelated()::class;
        $parent = array_find($resources, fn (Resource $other): bool => $other->model() === $model)
            ?? throw new LogicException("{$class} is nested under a {$model}, and the panel has no resource of them. Add the resource of the parent.");
        if ($parent->resolveParentRelationship() !== null) {
            throw new LogicException("{$class} is nested under ".$parent::class.', which is nested itself. Nest it under a resource that has pages of its own.');
        }
        $resource->nestIn($parent);
    }

    /**
     * Refuses a custom page under what isn't a page or a cluster, and two that one URL is at.
     *
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @param  array<string, string>  $slugs  What has each.
     */
    private static function address(array $resources, array $slugs): void
    {
        $pages = array_filter($resources, fn (Resource $resource): bool => $resource instanceof PageResource && $resource->page instanceof CustomPage);
        $addresses = array_map(fn (Resource $page): PageAddress => new PageAddress($page->declaredPath()), $pages);
        foreach ($addresses as $class => $address) {
            foreach ($address->prefixes() as $path) {
                $holder = $slugs[$path] ?? null;
                $above = $resources[$holder] ?? null;
                if ($above !== null && ! $above instanceof PageResource) {
                    throw new LogicException("{$class} has the slug [{$address->path}], which is under the records of {$holder}. Extend RecordPage, and list the page in the resource's recordSubNavigation().");
                }
                if ($holder !== null && $holder !== $class && ($above === null ? ! is_a($holder, Cluster::class, true) : $above->path() === '')) {
                    throw new LogicException("{$class} has the slug [{$address->path}], and {$holder} has what is under [{$path}]. Give it a `slug()` of its own.");
                }
            }
            foreach ($addresses as $other => $theirs) {
                if ($other !== $class && $address->names() !== [] && $address->isAmbiguousWith($theirs)) {
                    throw new LogicException("{$class} and {$other} are at the same URLs, as [{$address->path}] and [{$theirs->path}]. Give one a fixed segment of its own.");
                }
            }
        }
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
        return array_filter($this->resources, fn (Resource $resource): bool => ! $resource instanceof PageResource && $resource->lens() === null);
    }

    /** @return array<class-string, \Halogen\Resource<Model>> The pages, the lenses and what holds the panel's own actions too. */
    public function everything(): array
    {
        return $this->resources;
    }

    /** @param class-string $class The resource's. */
    public static function lensName(string $class, string $lens): string
    {
        return "{$class}#{$lens}";
    }

    /**
     * Where a list is, which a lens has under its resource's.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public static function listPath(Resource $resource): string
    {
        return $resource->declaredPath().($resource->lens() === null ? '' : "/lenses/{$resource->lens()->name}");
    }

    /**
     * The URL of the list that a visit came from, the resource's own or a lens's.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function listFrom(Resource $resource, string $previous): string
    {
        $path = parse_url($previous, PHP_URL_PATH);
        foreach ($resource->resolveLenses() as $lens) {
            $url = $this->url($resource->through($lens), 'index');
            if (parse_url($url, PHP_URL_PATH) === $path) {
                return $url;
            }
        }

        return $this->url($resource, 'index');
    }

    /** @return array<class-string, PageResource> */
    public function pages(): array
    {
        return array_filter($this->resources, fn (Resource $resource): bool => $resource instanceof PageResource && $resource->parentResource() === null && ! $resource->page instanceof PanelActionsPage);
    }

    /** @return array<class-string, PageResource> What holds the panel's own actions, such as the user menu's. */
    public function menus(): array
    {
        return array_filter($this->resources, fn (Resource $resource): bool => $resource instanceof PageResource && $resource->isPanelsOwn());
    }

    /**
     * The resources that open something to the programs of one of the servers.
     *
     * @return array<class-string, \Halogen\Resource<Model>>
     */
    public function programs(Server ...$servers): array
    {
        return array_filter($this->all(), fn (Resource $resource): bool => array_any($servers, fn (Server $server): bool => $server->access($resource)->isOpen()));
    }

    /** @return array<PageResource> The pages, and the user menu as the page of its actions. */
    public function withMenu(): array
    {
        return self::pagesOf($this->resources);
    }

    /**
     * Those of the panel itself that are at one URL. What a second factor's provider sets up shows on a page and is none.
     *
     * @param  array<Resource<*>>  $resources  By class.
     * @return array<PageResource>
     */
    public static function pagesOf(array $resources): array
    {
        return array_filter($resources, fn (Resource $resource, int|string $class): bool => $resource instanceof PageResource && $resource->parentResource() === null && ! $resource->hasValues() && ! is_a((string) $class, MultiFactorAuthenticationProvider::class, true), ARRAY_FILTER_USE_BOTH);
    }

    /** @return array<class-string, PageResource> Those of a resource's records. */
    public function recordPages(): array
    {
        return array_filter($this->resources, fn (Resource $resource): bool => $resource instanceof PageResource && $resource->parentResource() !== null);
    }

    /** Those of the panel, or of another one that a link leads to. */
    public static function of(?string $panel): self
    {
        if ($panel === null || CurrentPanel::is($panel)) {
            return app(self::class);
        }
        $made = fn (): self => app()->make(self::class, ['panel' => app(Panels::class)->get($panel), 'checks' => false]);
        if (CurrentPanel::id() === null) {
            return $made();
        }
        $current = app(self::class);

        return $current->others[$panel] ??= $made();
    }

    /** @return \Halogen\Resource<Model> */
    public function get(string $class): Resource
    {
        return $this->resources[$class] ?? $this->bound[$class] ?? throw new LogicException("The [{$this->panel->id}] panel has no resource or page {$class}.");
    }

    /**
     * What the panel lists the resource as, whatever class the container builds for it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return class-string<\Halogen\Resource<Model>|PanelPage>
     */
    public function listed(Resource $resource): string
    {
        /** @var class-string<\Halogen\Resource<Model>|PanelPage> */
        return array_find_key($this->resources, fn (Resource $listed): bool => $listed->lens() === null && $listed->declaredPath() === $resource->declaredPath())
            ?? throw new LogicException("The [{$this->panel->id}] panel has no resource at [{$resource->declaredPath()}].");
    }

    /**
     * Lets `get()` find the resource under the name that it answers, for the rest of the request.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function bind(Resource $resource): string
    {
        $name = $resource instanceof ManagedResource ? "{$resource->holder->path()}@{$resource->registered->name}" : $resource->path();
        $this->bound[$name] = $resource;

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
            $resource instanceof PageResource => [$verb, $resource->values()],
            $resource->isSimple() && $verb === 'create' => ['index', ['create' => 1]],
            $resource->isSimple() && $verb === 'edit' => ['index', ['edit' => $key]],
            default => [$verb, $key === null ? [] : ['record' => $key]],
        };
        $lens = $verb === 'index' ? $resource->lens() : null;
        if ($lens !== null) {
            $verb = "lenses.{$lens->name}.index";
        }
        if ($resource instanceof PageResource && $this->panel->tenancy->registration === $resource->page::class) {
            // It is outside every tenant, on whose host the request may be.
            return route("halogen.{$this->panel->id}.".self::routeName($resource).".{$verb}", $query, $isAbsolute || $this->panel->tenancy->domain !== null);
        }
        $isMenu = $resource instanceof PageResource && $resource->page instanceof PanelActionsPage;
        if ($isMenu && $this->panel->tenant !== null && $this->tenant->get() === null) {
            return $this->panel->url();
        }

        $isHome = $verb === 'index' && $resource->path() === '';

        return $this->route($isMenu || $isHome ? 'dashboard' : self::routeName($resource).".{$verb}", [...$query, ...self::parentParameter($resource, $record), ...$parameters], $isAbsolute);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return array{}|array{parent: mixed, grandparent?: mixed}
     */
    public static function parentParameter(Resource $resource, ?Model $record): array
    {
        if ($resource->parentResource() === null) {
            return [];
        }
        $parent = $resource->parentRecord() ?? ($record === null ? null : $resource->parentOf($record))
            ?? throw new LogicException('The pages of '.$resource::class.' are under a record of '.$resource->parentResource()::class.'. Name it, as in `indexUrl(parent: $record)`.');

        $above = self::parentParameter($resource->parentResource(), $parent);

        return [...($above === [] ? [] : ['grandparent' => $above['parent']]), 'parent' => $parent->getRouteKey()];
    }

    public function clusterUrl(Cluster $cluster): string
    {
        return $this->route($cluster->slug());
    }

    /** @param \Halogen\Resource<Model> $resource */
    public static function routeName(Resource $resource): string
    {
        return $resource->declaredPath() === '' ? 'dashboard' : str_replace('/', '.', $resource->declaredPath());
    }

    /** @param array<string, mixed> $parameters */
    public function route(string $name, array $parameters = [], bool $isAbsolute = false): string
    {
        $tenant = $this->tenant->get();
        // Another panel may have none, or others.
        $tenant = $this->panel->tenant !== null && $tenant instanceof $this->panel->tenant ? $tenant : null;

        return route("halogen.{$this->panel->id}.{$name}", [...($tenant === null ? [] : ['tenant' => $this->panel->tenancy->keyOf($tenant)]), ...$parameters], $isAbsolute);
    }

    /**
     * @param  class-string<RecordPage<*, *>>  $page
     * @param  class-string<\Halogen\Resource<*>>|null  $resource
     */
    public function recordPageUrl(string $page, Model $record, ?string $resource): string
    {
        $listed = array_values(array_filter($this->recordPages(), fn (PageResource $one): bool => $one->declaredClass() === $page && is_a($record, (string) $one->parentResource()?->model())
            && ($resource === null || $one->parentResource() instanceof $resource)));
        if (count($listed) !== 1) {
            throw new LogicException($listed === []
                ? "No resource of the [{$this->panel->id}] panel lists {$page} among the pages of a ".$record::class.'.'
                : "Several resources of the [{$this->panel->id}] panel list {$page}. Name one, as in `url(\$record, PostResource::class)`.");
        }

        return $this->url($listed[0]->under($record), 'index', isAbsolute: true);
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
