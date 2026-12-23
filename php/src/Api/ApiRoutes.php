<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Ai\ProgramAccess;
use Halogen\Ai\ProgramOperation;
use Halogen\Api\Middleware\AnswerProblems;
use Halogen\Api\Middleware\AuthenticateProgram;
use Halogen\Api\Middleware\LimitBody;
use Halogen\Api\Middleware\RefuseOtherHosts;
use Halogen\Http\Middleware\BindParent;
use Halogen\Http\Middleware\ServePanel;
use Halogen\Http\Middleware\UseLocale;
use Halogen\Http\PageResource;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Routing\Middleware\ThrottleRequests;
use Illuminate\Routing\Route;
use Illuminate\Routing\Router;

/** @internal */
final readonly class ApiRoutes
{
    private const array METHODS = ['GET', 'POST', 'PUT', 'PATCH', 'DELETE', 'OPTIONS'];

    public function __construct(private Router $router, private Container $container) {}

    /** The API's path, with the tenant's segment as the panel's URLs have it. */
    public static function path(PanelDefinition $panel): string
    {
        return ltrim("{$panel->path}/".($panel->tenant === null ? '' : '{tenant}/').'api', '/');
    }

    /** The API's path in the URL that the request called. */
    public static function root(Request $request): string
    {
        $route = $request->route();
        $root = $route instanceof Route ? $route->defaults['root'] ?? '' : '';
        $tenant = $route instanceof Route ? $route->originalParameter('tenant') : null;

        return str_replace('{tenant}', rawurlencode((string) $tenant), is_string($root) ? $root : '');
    }

    /** Registers the API before the panel's pages, whose patterns are wider. */
    public function register(PanelDefinition $panel): void
    {
        $path = self::path($panel);
        $this->router->get(Challenge::METADATA."/{$path}", MetadataController::class)
            ->middleware([ServePanel::class.":{$panel->id}", RefuseOtherHosts::class, ThrottleRequests::using(ApiLimits::OF_METADATA)])
            ->defaults('root', $path)
            ->name("halogen.{$panel->id}.api-metadata");
        $this->router->prefix($path)->name("halogen.{$panel->id}.api.")->middleware([
            ServePanel::class.":{$panel->id}",
            AnswerProblems::class,
            ThrottleRequests::using(ApiLimits::OF_NETWORK),
            LimitBody::class,
            AuthenticateProgram::class,
            ThrottleRequests::using(ApiLimits::OF_USER),
            UseLocale::class,
        ])->group(function (Router $router) use ($panel, $path): void {
            $this->methods($router, $path, 'openapi.json', ['GET' => ['openapi', OpenApiController::class]]);
            $this->methods($router, $path, 'runs/{run}', ['GET' => ['run', RunController::class]]);
            if ($panel->programs->api->searches ?? false) {
                $router->middleware(ThrottleRequests::using(ApiLimits::OF_SEARCH))
                    ->group(fn (Router $router) => $this->methods($router, $path, 'search', ['GET' => ['search', SearchController::class]]));
            }
            if ($panel->programs->api?->actions !== []) {
                $this->methods($router, $path, 'actions/{action}', ['POST' => ['panel-action', [ActionController::class, 'ofPanel']]]);
            }
            foreach (PanelResources::build($panel, $this->container) as $class => $resource) {
                if (! $resource instanceof PageResource && $resource->lens() === null && $resource->resolveApi()->isOpen()) {
                    $this->resource($router, $path, $class, $resource);
                }
            }
            $router->any('{path?}', static fn () => abort(404))->where('path', '.*')->defaults('root', $path)->name('missing');
        });
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function resource(Router $router, string $root, string $class, Resource $resource): void
    {
        $access = $resource->resolveApi();
        $parent = $resource->parentResource();
        $slug = $resource->slug();
        $path = $parent === null ? $slug : "{$parent->slug()}/{parent}/{$slug}";
        $paths = [
            $path => self::open($access, [
                'GET' => ["{$slug}.index", [RecordController::class, 'index'], ProgramOperation::ViewAny],
                'POST' => ["{$slug}.store", [RecordController::class, 'store'], ProgramOperation::Create],
            ]),
            "{$path}/{record}" => self::open($access, [
                'GET' => ["{$slug}.show", [RecordController::class, 'show'], ProgramOperation::View],
                'PATCH' => ["{$slug}.update", [RecordController::class, 'update'], ProgramOperation::Update],
                'DELETE' => ["{$slug}.destroy", [RecordController::class, 'destroy'], ProgramOperation::Delete],
            ]),
            "{$path}/actions/{action}" => self::open($access, ['POST' => ["{$slug}.run-action", [ActionController::class, 'ofResource'], ProgramOperation::Run]]),
            "{$path}/{record}/relationships/{relation}" => self::open($access, [
                'POST' => ["{$slug}.link-action", [RelationshipController::class, 'store'], ProgramOperation::Relate],
                'DELETE' => ["{$slug}.unlink-action", [RelationshipController::class, 'destroy'], ProgramOperation::Relate],
            ]),
        ];
        $router->middleware($parent === null ? [] : BindParent::class)->group(function (Router $router) use ($root, $class, $paths): void {
            foreach (array_filter($paths) as $path => $verbs) {
                $this->methods($router, $root, $path, $verbs, $class);
            }
        });
    }

    /**
     * @param  array<string, array{string, array{class-string, string}, ProgramOperation}>  $verbs
     * @return array<string, array{string, array{class-string, string}, ProgramOperation}>
     */
    private static function open(ProgramAccess $access, array $verbs): array
    {
        return array_filter($verbs, fn (array $verb): bool => $access->opens($verb[2]));
    }

    /**
     * Registers a path's methods, and an answer to the others that asks for the credential first.
     *
     * @param  array<string, array{string, class-string|array{class-string, string}, 2?: ProgramOperation}>  $verbs  The route's name and its action, by method.
     */
    private function methods(Router $router, string $root, string $path, array $verbs, ?string $resource = null): void
    {
        $allowed = implode(', ', isset($verbs['GET']) ? ['GET', 'HEAD', ...array_diff(array_keys($verbs), ['GET'])] : array_keys($verbs));
        $routes = [];
        foreach ($verbs as $method => [$name, $action]) {
            $routes[] = $router->match($method === 'GET' ? ['GET', 'HEAD'] : [$method], $path, $action)->name($name);
        }
        $routes[] = $router->match(array_values(array_diff(self::METHODS, array_keys($verbs))), $path, NotAllowedController::class)
            ->defaults('allowed', $allowed)
            ->name(str_replace(['/', '{', '}'], ['.', '', ''], $path).'.refused');
        foreach ($routes as $route) {
            $route->defaults('root', $root);
            if ($resource !== null) {
                $route->defaults('resource', $resource);
            }
        }
    }
}
