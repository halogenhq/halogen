<?php

declare(strict_types=1);

namespace Docs\Plugins\LowStock;

use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class LowStockCount extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $low = Product::query()->where('status', ProductStatus::Active)->where('stock', '<', config()->integer('stock-alerts.threshold'));

        return StatsOverview::make([Stat::count('Products low on stock', $low)]);
    }
}
