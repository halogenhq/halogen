<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Api\ApiLimits;
use Halogen\Api\Middleware\RefuseOtherHosts;
use Halogen\Http\Middleware\ServePanel;
use Halogen\PanelDefinition;
use Illuminate\Routing\Middleware\ThrottleRequests;
use Illuminate\Routing\Router;

/**
 * What a client calls without the user, outside the panel's session: the server's metadata, its tokens and its
 * registration.
 *
 * @internal
 */
final readonly class OAuthRoutes
{
    public const string METADATA = '.well-known/oauth-authorization-server';

    public function __construct(private Router $router) {}

    public function register(PanelDefinition $panel): void
    {
        $serve = [ServePanel::class.":{$panel->id}", RefuseOtherHosts::class];
        $this->router->get(rtrim(self::METADATA."/{$panel->path}", '/'), ServerMetadataController::class)
            ->middleware([...$serve, ThrottleRequests::using(ApiLimits::OF_METADATA)])
            ->name("halogen.{$panel->id}.oauth.metadata");
        $this->router->prefix(ltrim("{$panel->path}/oauth", '/'))->name("halogen.{$panel->id}.oauth.")->middleware($serve)->group(function (Router $router) use ($panel): void {
            $paths = [
                'token' => [[TokenController::class, 'issue'], OAuthLimits::OF_TOKENS],
                'revoke' => [[TokenController::class, 'revoke'], OAuthLimits::OF_TOKENS],
                ...($panel->programs->oauth->registersClients ?? false ? ['register' => [RegistrationController::class, OAuthLimits::OF_REGISTRATIONS]] : []),
            ];
            foreach ($paths as $path => [$action, $limiter]) {
                $router->post($path, $action)->middleware(ThrottleRequests::using($limiter))->name($path);
                // Before the panel's pages, whose tenant would be `oauth`.
                $router->match(['GET', 'HEAD', 'PUT', 'PATCH', 'DELETE'], $path, NotPostedController::class);
            }
        });
    }
}
