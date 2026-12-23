<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Cluster;
use Halogen\CustomPage;
use Halogen\FormPage;
use Halogen\Http\Controllers\ActionController;
use Halogen\Http\Controllers\BulkActionController;
use Halogen\Http\Controllers\BundleController;
use Halogen\Http\Controllers\CatalogController;
use Halogen\Http\Controllers\ClusterController;
use Halogen\Http\Controllers\DashboardController;
use Halogen\Http\Controllers\EditorController;
use Halogen\Http\Controllers\FileController;
use Halogen\Http\Controllers\FormStateController;
use Halogen\Http\Controllers\HomeController;
use Halogen\Http\Controllers\LoginController;
use Halogen\Http\Controllers\LogoutController;
use Halogen\Http\Controllers\OptionFormController;
use Halogen\Http\Controllers\OptionsController;
use Halogen\Http\Controllers\PageController;
use Halogen\Http\Controllers\RelationManagerController;
use Halogen\Http\Controllers\RelationPageController;
use Halogen\Http\Controllers\ResourceController;
use Halogen\Http\Controllers\SelectTableController;
use Halogen\Http\Controllers\UndoController;
use Halogen\Http\Controllers\UploadController;
use Halogen\Http\Middleware\AdmitMember;
use Halogen\Http\Middleware\AuthenticateSession;
use Halogen\Http\Middleware\AuthorizePage;
use Halogen\Http\Middleware\BindParent;
use Halogen\Http\Middleware\BindRelationManager;
use Halogen\Http\Middleware\EncryptCookies;
use Halogen\Http\Middleware\HandlePanelRequests;
use Halogen\Http\Middleware\IdentifyTenant;
use Halogen\Http\Middleware\KeepPageOfEndedSession;
use Halogen\Http\Middleware\PreventRequestForgery;
use Halogen\Http\Middleware\RedirectMember;
use Halogen\Http\Middleware\SendContentSecurityPolicy;
use Halogen\Http\Middleware\ServePanel;
use Halogen\Http\Middleware\StartSession;
use Halogen\Http\Middleware\UseLocale;
use Halogen\Http\Pages\OfRecord;
use Halogen\Page;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Table\Lens;
use Illuminate\Contracts\Container\Container;
use Illuminate\Cookie\Middleware\AddQueuedCookiesToResponse;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Http\Middleware\HandlePrecognitiveRequests;
use Illuminate\Routing\Middleware\SubstituteBindings;
use Illuminate\Routing\Middleware\ThrottleRequests;
use Illuminate\Routing\Route;
use Illuminate\Routing\Router;
use Illuminate\View\Middleware\ShareErrorsFromSession;

/** @internal */
final readonly class PanelRoutes
{
    // Never the host's `web` group. Its own Inertia middleware would set another asset version, and answer every visit
    // to the panel with a 409.
    private const array STACK = [
        SendContentSecurityPolicy::class,
        EncryptCookies::class,
        AddQueuedCookiesToResponse::class,
        StartSession::class,
        ShareErrorsFromSession::class,
        AuthenticateSession::class,
        UseLocale::class,
        KeepPageOfEndedSession::class,
        // Outside the checks after it, whose refusals it answers.
        HandlePanelRequests::class,
        PreventRequestForgery::class,
        SubstituteBindings::class,
    ];

    public function __construct(private Router $router, private Container $container, private RelationManagers $managers) {}

    public function group(PanelDefinition $panel): void
    {
        $this->router->middlewareGroup("halogen.{$panel->id}", [ServePanel::class.":{$panel->id}", ...self::STACK]);
    }

    public function register(PanelDefinition $panel): void
    {
        // Outside the session, which neither the bundle nor the messages read.
        $this->router->get("vendor/halogen-{$panel->renderer->id}/{file}", BundleController::class)
            ->where('file', '.*')
            ->defaults('renderer', $panel->renderer->id);
        $this->router->get("{$panel->path}/lang/{file}", CatalogController::class)->defaults('panel', $panel->id)->name("halogen.{$panel->id}.lang");
        // Its URL is the permission, which the browser's viewers send without the page's headers.
        $this->router->get("{$panel->path}/uploads/{as}", FileController::class)->whereIn('as', ['file', 'pdf', 'download'])->name("halogen.{$panel->id}.uploads.show");

        $this->router->prefix($panel->path)->name("halogen.{$panel->id}.")->middleware("halogen.{$panel->id}")
            ->group(function (Router $router) use ($panel): void {
                $router->withoutMiddleware(KeepPageOfEndedSession::class)->group(function (Router $router) use ($panel): void {
                    $router->middleware(RedirectMember::class)->group(function (Router $router): void {
                        $router->get('login', [LoginController::class, 'show'])->name('login');
                        $router->post('login', [LoginController::class, 'store'])->name('login.store');
                    });
                    $router->post('logout', LogoutController::class)->name('logout');
                    if ($panel->tenant !== null) {
                        // The renderer logs out under the page's path. A user who left the tenant still may.
                        $router->post('{tenant}/logout', LogoutController::class)->name('tenant.logout');
                    }
                });
                $router->middleware(AdmitMember::class.":halogen.{$panel->id}.login")->group(function (Router $router) use ($panel): void {
                    if ($panel->tenant === null) {
                        $this->pages($router, $panel);

                        return;
                    }
                    $router->get('/', HomeController::class)->name('home');
                    $router->prefix('{tenant}')->middleware(IdentifyTenant::class)->group(fn (Router $router) => $this->pages($router, $panel));
                });
            });
    }

    private function pages(Router $router, PanelDefinition $panel): void
    {
        $router->get('/', DashboardController::class)->name('dashboard');
        $router->post('uploads', UploadController::class)->name('uploads.store')
            ->middleware(ThrottleRequests::with(UploadController::PER_MINUTE, prefix: "halogen.{$panel->id}.uploads"));
        $resources = PanelResources::build($panel, $this->container);
        foreach ($resources as $class => $resource) {
            match (true) {
                $resource instanceof PageResource => $this->page($router, $class, $resource),
                $resource->lens() !== null => $this->lens($router, $class, $resource, $resource->lens()),
                default => $this->resource($router, $class, $resource),
            };
        }
        foreach (array_unique(array_filter(array_map(fn (Resource $resource): ?string => $resource->cluster(), $resources))) as $cluster) {
            $slug = Cluster::of($cluster)->slug();
            $router->get($slug, ClusterController::class)->name($slug)->defaults('cluster', $cluster);
        }
        // A page that the panel lacks is a 404 in its own shell.
        $router->fallback(fn () => abort(404))->name('missing');
    }

    /**
     * @param  class-string  $class
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function resource(Router $router, string $class, Resource $resource): void
    {
        $parent = $resource->parentResource();
        if ($parent === null) {
            $this->records($router, $class, $resource, $resource->path());

            return;
        }
        $router->middleware(BindParent::class)->group(fn (Router $router) => $this->records($router, $class, $resource, "{$parent->path()}/{parent}/{$resource->slug()}"));
    }

    /**
     * What a lens's list asks for. Its records' pages and actions are the resource's.
     *
     * @param  class-string  $class
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function lens(Router $router, string $class, Resource $resource, Lens $lens): void
    {
        $slug = PanelResources::listPath($resource);
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $routes = [
            'index' => $router->get($slug, [ResourceController::class, 'index']),
            'bulk-action' => $router->post("{$slug}/bulk-actions/{action}", BulkActionController::class)->middleware([$throttle, HandlePrecognitiveRequests::class]),
            'bulk-action.form-state' => $router->post("{$slug}/bulk-actions/{action}/form-state", [ActionController::class, 'bulkFormState'])->middleware($throttle),
            'bulk-action-options' => $router->get("{$slug}/bulk-actions/{action}/fields/{field}/options", [ActionController::class, 'bulkOptions']),
            'filter-options' => $router->get("{$slug}/filters/{filter}/options", [OptionsController::class, 'filter']),
        ];
        self::name(array_combine(array_map(fn (string $verb): string => "lenses.{$lens->name}.{$verb}", array_keys($routes)), $routes), $class, $resource);
    }

    /**
     * @param  class-string  $class
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function records(Router $router, string $class, Resource $resource, string $slug): void
    {
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $live = [$throttle, HandlePrecognitiveRequests::class];
        $routes = [
            'index' => $router->get($slug, [ResourceController::class, 'index']),
            ...($resource->isSimple() ? [] : [
                'create' => $router->get("{$slug}/create", [ResourceController::class, 'create']),
                'edit' => $router->get("{$slug}/{record}/edit", [ResourceController::class, 'edit']),
            ]),
            'show' => $router->get("{$slug}/{record}", [ResourceController::class, 'show']),
            'record-view' => $router->get("{$slug}/{record}/record-view", [ResourceController::class, 'recordView']),
            'store' => $router->post($slug, [ResourceController::class, 'store'])->middleware($live),
            'update' => $router->patch("{$slug}/{record}", [ResourceController::class, 'update'])->middleware($live),
            'form-state' => $router->post("{$slug}/form-state", [FormStateController::class, 'change'])->middleware($throttle),
            'form-action' => $router->post("{$slug}/form-actions/{action}", [FormStateController::class, 'run']),
            'bulk-action' => $router->post("{$slug}/bulk-actions/{action}", BulkActionController::class)->middleware($live),
            'bulk-action.form-state' => $router->post("{$slug}/bulk-actions/{action}/form-state", [ActionController::class, 'bulkFormState'])->middleware($throttle),
            'field-options' => $router->get("{$slug}/fields/{field}/options", [OptionsController::class, 'field']),
            'option-form' => $router->get("{$slug}/fields/{field}/option-form", [OptionFormController::class, 'create']),
            'option-form.store' => $router->post("{$slug}/fields/{field}/option-form", [OptionFormController::class, 'store'])->middleware($live),
            'option-form.edit' => $router->get("{$slug}/fields/{field}/option-form/{key}", [OptionFormController::class, 'edit']),
            'option-form.update' => $router->patch("{$slug}/fields/{field}/option-form/{key}", [OptionFormController::class, 'update'])->middleware($live),
            'field-table' => $router->get("{$slug}/fields/{field}/table", SelectTableController::class),
            'field-mentions' => $router->get("{$slug}/fields/{field}/mentions", [EditorController::class, 'mentions']),
            'block-form' => $router->get("{$slug}/fields/{field}/blocks/{block}", [EditorController::class, 'form']),
            'block-form.store' => $router->post("{$slug}/fields/{field}/blocks/{block}", [EditorController::class, 'preview']),
            'block-preview' => $router->post("{$slug}/fields/{field}/blocks/{block}/preview", [EditorController::class, 'storedPreview']),
            'filter-options' => $router->get("{$slug}/filters/{filter}/options", [OptionsController::class, 'filter']),
            'undo' => $router->post("{$slug}/undo/{token}", [UndoController::class, 'store']),
            'undo.forget' => $router->delete("{$slug}/undo/{token}", [UndoController::class, 'destroy']),
            'record-action' => $router->post("{$slug}/{record}/actions/{action}", [ActionController::class, 'record'])->middleware($live),
            'record-action.form-state' => $router->post("{$slug}/{record}/actions/{action}/form-state", [ActionController::class, 'formState'])->middleware($throttle),
            'action-modal' => $router->get("{$slug}/{record}/action-modal", [ActionController::class, 'modal']),
            'action-download' => $router->get("{$slug}/{record}/action-downloads/{token}", [ActionController::class, 'download']),
            'record-action-options' => $router->get("{$slug}/{record}/actions/{action}/fields/{field}/options", [ActionController::class, 'options']),
            'resource-action' => $router->post("{$slug}/actions/{action}", [ActionController::class, 'resource'])->middleware($live),
            'resource-action.form-state' => $router->post("{$slug}/actions/{action}/form-state", [ActionController::class, 'formState'])->middleware($throttle),
            'resource-action-options' => $router->get("{$slug}/actions/{action}/fields/{field}/options", [ActionController::class, 'options']),
            'bulk-action-options' => $router->get("{$slug}/bulk-actions/{action}/fields/{field}/options", [ActionController::class, 'bulkOptions']),
        ];
        foreach ($this->managers->pages($resource) as $manager) {
            $routes["relation.{$manager->slug()}"] = $router->get("{$slug}/{record}/{$manager->slug()}", RelationPageController::class)->defaults('relation', $manager->name);
        }
        self::name($routes, $class, $resource);
        if ($this->managers->of($resource) !== []) {
            $router->prefix("{$slug}/{owner}/relations/{relation}")->name(PanelResources::routeName($resource).'.relations.')->middleware(BindRelationManager::class)
                ->group(fn (Router $router) => $this->relations($router, $class));
        }
    }

    /** @param class-string $class */
    private function page(Router $router, string $class, PageResource $resource): void
    {
        $parent = $resource->parentResource();
        if ($parent === null) {
            $this->own($router, $class, $resource, $resource->path());

            return;
        }
        $router->middleware(BindParent::class)->group(fn (Router $router) => $this->own($router, $class, $resource, "{$parent->path()}/{parent}/{$resource->slug()}"));
    }

    private function own(Router $router, string $class, PageResource $resource, string $slug): void
    {
        $page = $resource->page;
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $live = [$throttle, HandlePrecognitiveRequests::class];
        $runs = ! $page instanceof OfRecord;
        $routes = $runs ? [
            'resource-action' => $router->post("{$slug}/actions/{action}", [ActionController::class, 'resource'])->middleware($live),
            'resource-action.form-state' => $router->post("{$slug}/actions/{action}/form-state", [ActionController::class, 'formState'])->middleware($throttle),
            'resource-action-options' => $router->get("{$slug}/actions/{action}/fields/{field}/options", [ActionController::class, 'options']),
        ] : [];
        if ($page instanceof Page) {
            $routes['index'] = $router->get($slug, [PageController::class, 'show']);
        }
        if ($page instanceof OfRecord && ! $page instanceof FormPage) {
            $routes['read-only'] = $router->patch($slug, fn () => abort(404));
        }
        if ($page instanceof FormPage) {
            $routes += [
                'update' => $router->patch($slug, [PageController::class, 'update'])->middleware($live),
                ...($runs ? [
                    'form-state' => $router->post("{$slug}/form-state", [FormStateController::class, 'change'])->middleware($throttle),
                    'form-action' => $router->post("{$slug}/form-actions/{action}", [FormStateController::class, 'run']),
                ] : []),
                'field-options' => $router->get("{$slug}/fields/{field}/options", [OptionsController::class, 'field']),
                'field-mentions' => $router->get("{$slug}/fields/{field}/mentions", [EditorController::class, 'mentions']),
                'block-form' => $router->get("{$slug}/fields/{field}/blocks/{block}", [EditorController::class, 'form']),
                'block-form.store' => $router->post("{$slug}/fields/{field}/blocks/{block}", [EditorController::class, 'preview']),
                'block-preview' => $router->post("{$slug}/fields/{field}/blocks/{block}/preview", [EditorController::class, 'storedPreview']),
            ];
        }
        if ($page instanceof CustomPage) {
            $routes['index'] = $router->get($slug, [PageController::class, 'custom']);
            foreach ($page->handlers() as $name => $handler) {
                $routes["handler.{$name}"] = $router->post("{$slug}/{$name}", $handler);
            }
        }
        foreach ($routes as $route) {
            $route->middleware(AuthorizePage::class.":{$class}");
        }
        self::name($routes, $class, $resource);
    }

    /**
     * @param  array<string, Route>  $routes
     * @param  \Halogen\Resource<Model>  $resource
     */
    private static function name(array $routes, string $class, Resource $resource): void
    {
        foreach ($routes as $verb => $route) {
            $route->name(PanelResources::routeName($resource).".{$verb}")->defaults('resource', $class);
        }
    }

    /**
     * Those of the related records, which `BindRelationManager` gives a resource of their own.
     *
     * @param  class-string  $class
     */
    private function relations(Router $router, string $class): void
    {
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $live = [$throttle, HandlePrecognitiveRequests::class];
        $routes = [
            'store' => $router->post('/', [RelationManagerController::class, 'store'])->middleware($live),
            'form-state' => $router->post('form-state', [FormStateController::class, 'change'])->middleware($throttle),
            'field-options' => $router->get('fields/{field}/options', [OptionsController::class, 'field']),
            'field-table' => $router->get('fields/{field}/table', SelectTableController::class),
            'field-mentions' => $router->get('fields/{field}/mentions', [EditorController::class, 'mentions']),
            'block-form' => $router->get('fields/{field}/blocks/{block}', [EditorController::class, 'form']),
            'block-form.store' => $router->post('fields/{field}/blocks/{block}', [EditorController::class, 'preview']),
            'block-preview' => $router->post('fields/{field}/blocks/{block}/preview', [EditorController::class, 'storedPreview']),
            'filter-options' => $router->get('filters/{filter}/options', [OptionsController::class, 'filter']),
            'bulk-action' => $router->post('bulk-actions/{action}', BulkActionController::class)->middleware($live),
            'bulk-action.form-state' => $router->post('bulk-actions/{action}/form-state', [ActionController::class, 'bulkFormState'])->middleware($throttle),
            'bulk-action-options' => $router->get('bulk-actions/{action}/fields/{field}/options', [ActionController::class, 'bulkOptions']),
            'resource-action' => $router->post('actions/{action}', [ActionController::class, 'resource'])->middleware($live),
            'resource-action.form-state' => $router->post('actions/{action}/form-state', [ActionController::class, 'formState'])->middleware($throttle),
            'resource-action-options' => $router->get('actions/{action}/fields/{field}/options', [ActionController::class, 'options']),
            'resource-action-table' => $router->get('actions/{action}/fields/{field}/table', [SelectTableController::class, 'action']),
            'edit' => $router->get('{record}', [RelationManagerController::class, 'edit']),
            'update' => $router->patch('{record}', [RelationManagerController::class, 'update'])->middleware($live),
            'action-modal' => $router->get('{record}/action-modal', [ActionController::class, 'modal']),
            'record-action' => $router->post('{record}/actions/{action}', [ActionController::class, 'record'])->middleware($live),
            'record-action.form-state' => $router->post('{record}/actions/{action}/form-state', [ActionController::class, 'formState'])->middleware($throttle),
            'record-action-options' => $router->get('{record}/actions/{action}/fields/{field}/options', [ActionController::class, 'options']),
        ];
        foreach ($routes as $verb => $route) {
            $route->name($verb)->defaults('resource', $class);
        }
    }
}
