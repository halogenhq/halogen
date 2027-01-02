<?php

declare(strict_types=1);

namespace Docs\RecordPages\Header;

// #region resources/record-pages/header
use App\Models\OrderItem;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class UnitsSold extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $items = OrderItem::query()->whereBelongsTo($context->record(Product::class));

        return StatsOverview::make([Stat::sum('Units sold', $items, (new Columns(OrderItem::class))->quantity)]);
    }
}
// #endregion resources/record-pages/header
