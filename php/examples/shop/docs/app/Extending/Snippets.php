<?php

declare(strict_types=1);

namespace Docs\Extending;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\React\React;
use Illuminate\Auth\Middleware\RedirectIfAuthenticated;
use Illuminate\Routing\Router;

final class Snippets
{
    public static function routes(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/authenticated-routes
            ->authenticatedRoutes(fn (Router $router) => $router->get(
                'pending-orders',
                fn (): string => (string) Order::query()->where('status', OrderStatus::Pending)->count(),
            ));
        // #endregion panels/index/authenticated-routes
    }

    public static function boot(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/index/on-boot
            ->onBoot(function (PanelInfo $panel): void {
                RedirectIfAuthenticated::redirectUsing(fn (): string => url($panel->path));
            });
        // #endregion panels/index/on-boot
    }
}
