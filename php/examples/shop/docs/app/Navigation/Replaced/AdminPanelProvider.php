<?php

declare(strict_types=1);

namespace Docs\Navigation\Replaced;

use App\Admin\CategoryResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/navigation/5
            ->resources([ProductResource::class, CategoryResource::class, TagResource::class])
            ->navigationItems([
                NavigationItem::for(CategoryResource::class)->parentItem(ProductResource::class),
            ]);
        // #endregion panels/navigation/5
    }
}
