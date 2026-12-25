<?php

declare(strict_types=1);

namespace Docs\Tutorial\Catalog;

use App\Admin\CategoryResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\ProductResource;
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
            // #region getting-started/tutorial/products-11
            ->navigationGroups([
                NavigationGroup::make('Catalog')->icon(Icon::Store),
            ])
            ->resources([
                ProductResource::class,
                CategoryResource::class,
            ])
            // #endregion getting-started/tutorial/products-11
            ->favicon('/favicon.svg');
    }
}
