<?php

declare(strict_types=1);

namespace Docs\Navigation\PerUser;

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Models\User;
use Halogen\Navigation\NavigationBuilder;
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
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
            ->accessFor('open-admin')
            // #region panels/navigation/6
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
                TagResource::class,
            ])
            ->navigationUsing(function (NavigationBuilder $sidebar, User $user): NavigationBuilder {
                $sales = [
                    NavigationItem::for(OrderResource::class),
                    NavigationItem::for(CustomerResource::class),
                ];
                if (! $user->isAdmin()) {
                    return $sidebar->items([...$sales, NavigationItem::for(ProductResource::class)]);
                }

                return $sidebar
                    ->group(NavigationGroup::make('Sales')->icon(Icon::ShoppingCart), $sales)
                    ->group(NavigationGroup::make('Catalog')->icon(Icon::Store), [
                        NavigationItem::for(ProductResource::class),
                        NavigationItem::for(CategoryResource::class),
                    ]);
            });
        // #endregion panels/navigation/6
    }
}
