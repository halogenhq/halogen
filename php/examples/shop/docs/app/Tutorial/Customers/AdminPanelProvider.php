<?php

declare(strict_types=1);

namespace Docs\Tutorial\Customers;

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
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
            ->pages([ShopDashboard::class])
            // #region getting-started/tutorial-orders/customers-4
            ->navigationGroups([
                NavigationGroup::make('Sales')->icon(Icon::ShoppingCart),
                NavigationGroup::make('Catalog')->icon(Icon::Store),
            ])
            ->formDefaults(FormDefaults::make()->withoutSeconds())
            ->resources([
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
            ])
            // #endregion getting-started/tutorial-orders/customers-4
            ->favicon('/favicon.svg');
    }
}
