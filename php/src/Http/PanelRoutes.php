<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Http\Controllers\BundleController;
use Halogen\Http\Controllers\CatalogController;
use Halogen\Http\Controllers\LoginController;
use Halogen\Http\Middleware\EncryptCookies;
use Halogen\Http\Middleware\HandlePanelRequests;
use Halogen\Http\Middleware\SendContentSecurityPolicy;
use Halogen\Http\Middleware\ServePanel;
use Halogen\PanelDefinition;
use Illuminate\Cookie\Middleware\AddQueuedCookiesToResponse;
use Illuminate\Foundation\Http\Middleware\PreventRequestForgery;
use Illuminate\Routing\Middleware\SubstituteBindings;
use Illuminate\Routing\Router;
use Illuminate\Session\Middleware\StartSession;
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
        PreventRequestForgery::class,
        SubstituteBindings::class,
        HandlePanelRequests::class,
    ];

    public function __construct(private Router $router) {}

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
        $this->router->get("{$panel->path}/lang/{locale}.js", CatalogController::class)->name("halogen.{$panel->id}.lang");

        $this->router->prefix($panel->path)->name("halogen.{$panel->id}.")->middleware("halogen.{$panel->id}")
            ->group(function (Router $router): void {
                $router->get('login', [LoginController::class, 'show'])->name('login');
            });
    }
}
