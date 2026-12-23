<?php

declare(strict_types=1);

namespace App\Providers;

// #region panels/index/1
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->brandName('Shop')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
                OrderItemResource::class,
                TagResource::class,
            ])
            ->pages([ShopDashboard::class]);
    }
}
// #endregion panels/index/1
