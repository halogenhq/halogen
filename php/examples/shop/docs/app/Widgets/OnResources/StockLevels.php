<?php

declare(strict_types=1);

namespace Docs\Widgets\OnResources;

// #region widgets/dashboards/widgets-1
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class StockLevels extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $active = $context->scope(Product::query())->where('status', ProductStatus::Active);

        return StatsOverview::make([
            Stat::count('Active products', $active),
            Stat::count('Low on stock', $active->clone()->whereBetween('stock', [1, 9]))
                ->description('Below 10 units')
                ->icon(Icon::TriangleExclamationPoint)
                ->color(Color::Warning),
            Stat::count('Sold out', $active->clone()->where('stock', '<=', 0))->color(Color::Danger),
        ]);
    }
}
// #endregion widgets/dashboards/widgets-1
