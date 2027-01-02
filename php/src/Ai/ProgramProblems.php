<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Firebase\JWT\JWT;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Ai\OAuth\Client;
use Halogen\Ai\OAuth\Code;
use Halogen\Ai\OAuth\Consent;
use Halogen\Ai\OAuth\Identity;
use Halogen\Ai\OAuth\Token;
use Halogen\Api\ApiRoutes;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceActions;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramFiles;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\ResourceWithoutPages;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Route as Router;
use Illuminate\Support\Facades\Schema;
use Laravel\Mcp\Facades\Mcp;
use Laravel\Sanctum\PersonalAccessToken;

/**
 * What a panel opens to programs that it can't serve, for the boot check.
 *
 * @internal
 */
final class ProgramProblems
{
    // What the API itself has under its root.
    private const array RESERVED = ['actions', 'runs', 'search'];

    /**
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @return list<string>
     */
    public static function of(PanelDefinition $panel, array $resources, RelationManagers $managers, ResourceActions $actions): array
    {
        $settings = $panel->programs;
        $problems = array_keys(array_filter([
            'accessTokens() needs Laravel Sanctum: run `composer require laravel/sanctum`.' => $settings->hasTokens && ! class_exists(PersonalAccessToken::class),
            'identityProvider() needs php-jwt: run `composer require firebase/php-jwt`.' => ($settings->oauth->identityProvider ?? null) !== null && ! class_exists(JWT::class),
            'identityProvider() gives tokens of the MCP server alone: add `mcp()` to the panel.' => ($settings->oauth->identityProvider ?? null) !== null && $settings->mcp === null,
            'mcp() needs Laravel MCP: run `composer require laravel/mcp`.' => $settings->mcp !== null && ! class_exists(Mcp::class),
            ...array_fill_keys(array_map(fn (Server $server): string => "{$server->value}() has nothing to sign in with: add `accessTokens()` or `oauth()` to the panel.", $settings->servers()), ! $settings->keepAccess()),
            'oauth() has no server to give tokens for: add `api()` or `mcp()` to the panel.' => $settings->oauth !== null && ! $settings->servesPrograms(),
        ]));
        // The assistant calls the tools of the MCP server, which the resources open in one place.
        $servers = array_unique([...$settings->servers(), ...($panel->assistant === null ? [] : [Server::Mcp])], SORT_REGULAR);
        $pages = PanelResources::pagesOf($resources);
        foreach ($settings->servers() as $server) {
            foreach ($settings->actionsOf($server) as $class) {
                $places = array_filter($pages, fn (Resource $page): bool => $actions->opened($page, $class) !== null);
                if (count($places) !== 1) {
                    $problems[] = "{$server->value}(): {$class} is on ".($places === [] ? 'no page of the panel and not in its user menu.' : count($places).' pages of the panel, and a program can\'t say which.');
                }
            }
        }
        $openers = array_unique(array_merge([], ...array_map(fn (Resource $resource): array => $resource->openers(), array_values($resources))));
        foreach (array_filter($openers) as $plugin) {
            $problems[] = "plugins(): [{$plugin}] calls openToAi() in its resourcesUsing(), which only the application may, since it opens the panel's records to AI. Ask for it in the plugin's documentation.";
        }
        foreach ($resources as $resource) {
            if (! $resource instanceof PageResource && $resource->lens() === null) {
                foreach ($servers as $server) {
                    array_push($problems, ...self::ofResource($resource, $server, $managers, $actions));
                }
            }
        }

        return $problems;
    }

    /** @return list<string> The tables that the panel's tokens need and the database lacks. */
    public static function migrated(PanelDefinition $panel): array
    {
        $tables = [
            ...($panel->programs->hasTokens ? ['halogen_access_tokens'] : []),
            ...($panel->programs->oauth === null ? [] : array_map(fn (string $class): string => (new $class)->getTable(), [Client::class, Consent::class, Identity::class, Code::class, Token::class])),
        ];

        return array_values(array_map(
            fn (string $table): string => "The database has no table [{$table}]: run `php artisan vendor:publish --tag=halogen-ai-migrations`, then `php artisan migrate`.",
            array_filter($tables, fn (string $table): bool => ! Schema::hasTable($table)),
        ));
    }

    /** What hides where a client reads how to sign in, which Laravel MCP's own routes do as they come first. */
    public static function hidden(PanelDefinition $panel): ?string
    {
        $routes = Router::getRoutes();
        foreach (['mcp-metadata', 'api-metadata', 'oauth.metadata'] as $name) {
            $route = $routes->getByName("halogen.{$panel->id}.{$name}");
            // Laravel tries the routes of a host before any other.
            if ($route === null || $route->getDomain() !== null) {
                continue;
            }
            $first = $routes->match(Request::create(ServerAddress::url($route->uri())));
            if ($first->getName() !== $route->getName()) {
                return "The route [{$first->uri()}] answers at [/{$route->uri()}], where a client reads how to sign in to the panel: register it after the panel's. If it is Laravel MCP's, call `Mcp::oauthRoutes()` in the `then` of `withRouting()` in `bootstrap/app.php`.";
            }
        }

        return null;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<string>
     */
    private static function ofResource(Resource $resource, Server $server, RelationManagers $managers, ResourceActions $actions): array
    {
        $access = $server->access($resource);
        if (! $access->isOpen()) {
            return [];
        }
        $at = $resource::class.($server === Server::Mcp ? '::ai()' : '::api()');
        $problems = array_map(fn (string $problem): string => "{$at} {$problem}", array_keys(array_filter([
            'can\'t serve ['.$resource->slug().'], which the API has of its own: give the resource another `slug()`.' => $server === Server::Api && in_array($resource->slug(), self::RESERVED, true),
            'can\'t serve ['.ApiRoutes::FILES.'] under ['.$resource->parentResource()?->slug().'], whose records serve their files there: give the resource another `slug()`.' => $server === Server::Api && $resource->slug() === ApiRoutes::FILES && self::servesFiles($resource->parentResource()),
            'opens delete(), and neither the rows nor a page of a record has a DeleteAction.' => $access->opens(ProgramOperation::Delete) && $resource->hasPages() && ! $actions->has($resource, 'delete'),
            'opens create(), and the resource\'s `hasCreatePage()` says that nobody creates one.' => $access->opens(ProgramOperation::Create) && ! $resource->hasCreatePage(),
            'opens a write, and the resource has no `$input`.' => ($access->opens(ProgramOperation::Create) || $access->opens(ProgramOperation::Update)) && $resource instanceof ResourceWithoutPages && $resource->input() === null && $access->input === null,
        ])));
        $names = [];
        foreach ($access->actions as $class) {
            $action = $actions->opened($resource, $class);
            $reason = match (true) {
                $action === null => 'which no place of the resource has.',
                ! self::runs($action) => 'which only the panel\'s pages run.',
                isset($names[$action->name]) => "whose name [{$action->name}] another one has.",
                default => null,
            };
            if ($reason !== null) {
                $problems[] = "{$at} opens {$class}, {$reason}";
            }
            $names[$action->name ?? ''] = true;
        }
        $registered = array_map(fn (RegisteredManager $one): string => $one->manager::class, $managers->of($resource));
        foreach (array_diff($access->relationManagers, $registered) as $class) {
            $problems[] = "{$at} opens {$class}, which `relationManagers()` doesn't list.";
        }

        return $problems;
    }

    /** @param \Halogen\Resource<Model>|null $parent */
    private static function servesFiles(?Resource $parent): bool
    {
        return $parent !== null && ProgramFiles::places(new Exposed($parent, $parent->resolveApi(), address: '')) !== [];
    }

    /** Whether a program runs the action, and not only the panel's pages. */
    public static function runs(BoundAction $action): bool
    {
        return $action->handler !== null
            ? in_array($action->kind, [ActionKind::Record, ActionKind::Resource, ActionKind::Bulk], true)
            : $action->kind === ActionKind::Bulk && array_any(['delete', 'restore', 'force-delete'], $action->isBuiltin(...));
    }
}
