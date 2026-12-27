<?php

declare(strict_types=1);

namespace Halogen\Mcp;

use Halogen\Api\ApiLimits;
use Halogen\Api\Challenge;
use Halogen\Api\MetadataController;
use Halogen\Api\Middleware\AnswerProblems;
use Halogen\Api\Middleware\AuthenticateProgram;
use Halogen\Api\Middleware\LimitBody;
use Halogen\Api\Middleware\RefuseOtherHosts;
use Halogen\Http\Middleware\ServePanel;
use Halogen\Http\Middleware\UseLocale;
use Halogen\Mcp\Middleware\ChallengeScope;
use Halogen\Mcp\Middleware\KeepScreens;
use Halogen\Mcp\Middleware\RefuseForeignOrigins;
use Halogen\PanelDefinition;
use Illuminate\Routing\Middleware\ThrottleRequests;
use Illuminate\Routing\Router;
use Laravel\Mcp\Facades\Mcp as McpFacade;
use Laravel\Mcp\Server\Middleware\AddWwwAuthenticateHeader;
use Laravel\Mcp\Server\Middleware\ValidateOrigin;

/** @internal */
final readonly class McpRoutes
{
    public function __construct(private Router $router) {}

    /**
     * Registers the server before the panel's pages, whose patterns are wider. A panel with tenants has it under each and at
     * its own URL, where a client that isn't in one learns that it needs one.
     */
    public function register(PanelDefinition $panel): void
    {
        // The boot check asks for the package.
        if (! class_exists(McpFacade::class)) {
            return;
        }
        $root = ltrim("{$panel->path}/mcp", '/');
        $this->serve($panel, $panel->host(), $root, 'mcp');
        if ($panel->tenant !== null) {
            $this->serve($panel, $panel->tenantHost(), ltrim($panel->path.$panel->tenancy->path('{tenant}').'/mcp', '/'), 'tenant-mcp');
        }
    }

    private function serve(PanelDefinition $panel, ?string $host, string $path, string $name): void
    {
        $this->router->group($host === null ? [] : ['domain' => $host], function () use ($panel, $path, $name): void {
            $this->router->get(Challenge::METADATA."/{$path}", MetadataController::class)
                ->middleware([ServePanel::class.":{$panel->id}", RefuseOtherHosts::class, ThrottleRequests::using(ApiLimits::OF_METADATA)])
                ->setDefaults(['root' => $path, 'server' => 'mcp'])
                ->name("halogen.{$panel->id}.{$name}-metadata");
            $this->router->middleware([
                ServePanel::class.":{$panel->id}",
                AnswerProblems::class,
                RefuseOtherHosts::class,
                ThrottleRequests::using(ApiLimits::OF_NETWORK),
                RefuseForeignOrigins::class,
                LimitBody::class,
            ])->withoutMiddleware([ValidateOrigin::class, AddWwwAuthenticateHeader::class])->group(function () use ($panel, $path, $name): void {
                McpFacade::web($path, McpServer::class)
                    ->middleware([AuthenticateProgram::class, UseLocale::class, ChallengeScope::class, KeepScreens::class])
                    ->setDefaults(['root' => $path, 'server' => 'mcp'])
                    ->name("halogen.{$panel->id}.{$name}");
            });
        });
    }
}
