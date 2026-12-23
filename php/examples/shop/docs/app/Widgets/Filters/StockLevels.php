<?php

declare(strict_types=1);

namespace Docs\Widgets\Filters;

use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

/** @extends StatsOverviewWidget<ReportFilters> */
final class StockLevels extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        // #region widgets/dashboards/filtered-stock
        $products = $context->scope(Product::query());

        if ($context->filters->category_id !== null) {
            $products->where('category_id', $context->filters->category_id);
        }
        // #endregion widgets/dashboards/filtered-stock

        return StatsOverview::make([
            Stat::count('Active products', $products->clone()->where('status', ProductStatus::Active)),
            Stat::count('Sold out', $products->clone()->where('stock', '<=', 0)),
        ]);
    }
}
