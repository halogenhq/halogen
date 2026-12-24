<?php

declare(strict_types=1);

namespace Docs\Navigation\Groups;

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Halogen\Navigation\NavigationGroup;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Icon;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/1
            ->navigationGroups([
                NavigationGroup::make('Sales')->icon(Icon::ShoppingCart),
                NavigationGroup::make('Catalog')->icon(Icon::Store)->collapsible(),
            ])
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
                TagResource::class,
            ]);
        // #endregion panels/navigation/1
    }
}
