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
use Halogen\Http\Controllers\FormStateController;
use Halogen\Http\Controllers\HomeController;
use Halogen\Http\Controllers\LoginController;
use Halogen\Http\Controllers\LogoutController;
use Halogen\Http\Controllers\OptionFormController;
use Halogen\Http\Controllers\OptionsController;
use Halogen\Http\Controllers\PageController;
use Halogen\Http\Controllers\ResourceController;
use Halogen\Http\Controllers\SelectTableController;
use Halogen\Http\Middleware\AdmitMember;
use Halogen\Http\Middleware\AuthenticateSession;
use Halogen\Http\Middleware\AuthorizePage;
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
use Halogen\Page;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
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

    public function __construct(private Router $router, private Container $container) {}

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
        $resources = PanelResources::build($panel, $this->container);
        foreach ($resources as $class => $resource) {
            $resource instanceof PageResource ? $this->page($router, $class, $resource) : $this->resource($router, $class, $resource);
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
        $slug = $resource->path();
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $live = [$throttle, HandlePrecognitiveRequests::class];
        $routes = [
            'index' => $router->get($slug, [ResourceController::class, 'index']),
            ...($resource->isSimple() ? [] : [
                'create' => $router->get("{$slug}/create", [ResourceController::class, 'create']),
                'show' => $router->get("{$slug}/{record}", [ResourceController::class, 'show']),
                'edit' => $router->get("{$slug}/{record}/edit", [ResourceController::class, 'edit']),
            ]),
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
            'filter-options' => $router->get("{$slug}/filters/{filter}/options", [OptionsController::class, 'filter']),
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
        self::name($routes, $class, $resource);
    }

    /** @param class-string $class */
    private function page(Router $router, string $class, PageResource $resource): void
    {
        $slug = $resource->path();
        $page = $resource->page;
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $live = [$throttle, HandlePrecognitiveRequests::class];
        $routes = [
            'resource-action' => $router->post("{$slug}/actions/{action}", [ActionController::class, 'resource'])->middleware($live),
            'resource-action.form-state' => $router->post("{$slug}/actions/{action}/form-state", [ActionController::class, 'formState'])->middleware($throttle),
            'resource-action-options' => $router->get("{$slug}/actions/{action}/fields/{field}/options", [ActionController::class, 'options']),
        ];
        if ($page instanceof Page) {
            $routes['index'] = $router->get($slug, [PageController::class, 'show']);
        }
        if ($page instanceof FormPage) {
            $routes += [
                'update' => $router->patch($slug, [PageController::class, 'update'])->middleware($live),
                'form-state' => $router->post("{$slug}/form-state", [FormStateController::class, 'change'])->middleware($throttle),
                'form-action' => $router->post("{$slug}/form-actions/{action}", [FormStateController::class, 'run']),
                'field-options' => $router->get("{$slug}/fields/{field}/options", [OptionsController::class, 'field']),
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
}
