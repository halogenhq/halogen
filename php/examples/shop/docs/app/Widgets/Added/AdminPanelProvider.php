<?php

declare(strict_types=1);

namespace Docs\Widgets\Added;

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Docs\Widgets\OnResources\StockLevels;
use Docs\Widgets\OrdersToPack;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        $panel = Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->resources([
                CategoryResource::class,
                CustomerResource::class,
                OrderItemResource::class,
                OrderResource::class,
                ProductResource::class,
                TagResource::class,
            ])
            ->pages([ShopDashboard::class]);

        // #region widgets/dashboards/panel-widget
        return $panel->widgets([
            OrdersToPack::class,
            StockLevels::make()->visibleFor('view-revenue'),
        ]);
        // #endregion widgets/dashboards/panel-widget
    }
}
