<?php

declare(strict_types=1);

namespace App\Providers;

// #region panels/index/1
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\Plugins\StockAlerts;
use App\Admin\ProductResource;
use App\Admin\ProductTranslations;
use App\Admin\TagResource;
use App\Plugins\ProductReorderPoints;
use Halogen\Mcp\Mcp;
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
            ->accessTokens()
            ->mcp(Mcp::make())
            // #region forms/translatable-fields/panel
            // The store sells in English and Vietnamese, whatever language the team reads.
            ->contentLocale('en', 'English')
            ->contentLocale('vi', 'Vietnamese')
            ->translationDriver(ProductTranslations::class)
            // #endregion forms/translatable-fields/panel
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
                OrderItemResource::class,
                TagResource::class,
            ])
            ->pages([ShopDashboard::class])
            ->plugins([ProductReorderPoints::make(), StockAlerts::make()]);
    }
}
// #endregion panels/index/1
