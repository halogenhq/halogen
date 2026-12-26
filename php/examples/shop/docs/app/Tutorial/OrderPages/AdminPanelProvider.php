<?php

declare(strict_types=1);

namespace Docs\Tutorial\OrderPages;

// #region getting-started/tutorial-orders/view-page-7
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use Halogen\Form\FormDefaults;
use Halogen\Navigation\NavigationGroup;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Icon;

class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->brandName('Shop')
            ->brandLogo('/logo.svg')
            ->darkModeBrandLogo('/logo-dark.svg')
            ->brandLogoHeight('1.75rem')
            ->favicon('/favicon.svg')
            ->pages([ShopDashboard::class])
            ->navigationGroups([
                NavigationGroup::make('Sales')->icon(Icon::ShoppingCart),
                NavigationGroup::make('Catalog')->icon(Icon::Store),
            ])
            ->formDefaults(FormDefaults::make()->withoutSeconds())
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
                OrderItemResource::class,
            ]);
    }
}
// #endregion getting-started/tutorial-orders/view-page-7
