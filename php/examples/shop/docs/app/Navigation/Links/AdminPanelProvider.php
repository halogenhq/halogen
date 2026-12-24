<?php

declare(strict_types=1);

namespace Docs\Navigation\Links;

use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Models\Order;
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
            ->accessFor('view-panel')
            // #region panels/navigation/2
            ->resources([OrderResource::class, CustomerResource::class])
            ->navigationItems([
                NavigationItem::make('New order')
                    ->urlUsing(fn (): string => OrderResource::createUrl())
                    ->icon(Icon::CirclePlus)
                    ->group('Sales')
                    ->sort(0)
                    ->visibleFor('create', Order::class),
                NavigationItem::make('Storefront')
                    ->url('https://shop.example.com')
                    ->openUrlInNewTab()
                    ->icon(Icon::ExternalLink),
            ]);
        // #endregion panels/navigation/2
    }
}
