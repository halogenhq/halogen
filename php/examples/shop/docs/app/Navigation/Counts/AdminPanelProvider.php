<?php

declare(strict_types=1);

namespace Docs\Navigation\Counts;

use Docs\Navigation\Cluster\CatalogCluster;
use Docs\Navigation\Cluster\CategoryResource;
use Docs\Navigation\Cluster\ProductResource;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Color;
use Halogen\Schema\NavigationBadge;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/navigation/clusters-6
            ->resources([ProductResource::class, CategoryResource::class])
            ->navigationItems([
                NavigationItem::for(CatalogCluster::class)->badgeUsing(function (): ?NavigationBadge {
                    $low = (new ProductResource)->scopedQuery()->where('stock', '<=', 5)->count();

                    return $low === 0 ? null : new NavigationBadge((string) $low, Color::Danger, 'Products low on stock');
                }),
            ]);
        // #endregion panels/navigation/clusters-6
    }
}
