<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Http\PanelRoutes;
use Illuminate\Support\ServiceProvider;

abstract class PanelProvider extends ServiceProvider
{
    abstract public function panel(): Panel;

    public function boot(Panels $panels, PanelRoutes $routes): void
    {
        $panel = $this->panel()->definition();
        $panels->add($panel);
        $routes->group($panel);
        if (! $this->app->routesAreCached()) {
            $routes->register($panel);
        }
        $this->app->booted(function () use ($panel): void {
            $info = $panel->info();
            foreach ($panel->extensions->boot as $callback) {
                $callback($info);
            }
        });
        if ($panel->renderer !== null) {
            $this->publishes(
                [$panel->renderer->directory => public_path("vendor/halogen-{$panel->renderer->id}")],
                ['halogen-assets', 'laravel-assets'],
            );
        }
    }
}
