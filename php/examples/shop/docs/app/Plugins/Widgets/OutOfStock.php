<?php

declare(strict_types=1);

namespace Docs\Plugins\Widgets;

// #region extending/build-a-plugin/reference-9
use App\Models\Product;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class OutOfStock extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $soldOut = $context->scope(Product::query())->where('stock', 0);

        return StatsOverview::make([Stat::count('Out of stock', $soldOut)]);
    }
}
// #endregion extending/build-a-plugin/reference-9
