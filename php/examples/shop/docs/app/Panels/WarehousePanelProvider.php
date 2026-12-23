<?php

declare(strict_types=1);

namespace Docs\Panels;

// #region panels/index/multiple-panels-1
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class WarehousePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('warehouse')
            ->brandName('Warehouse')
            ->renderer(React::class)
            ->accessFor('open-warehouse')
            ->resources([OrderResource::class, ProductResource::class])
            ->homeUrlUsing(fn (): string => OrderResource::indexUrl())
            ->topNavigation();
    }
}
// #endregion panels/index/multiple-panels-1
