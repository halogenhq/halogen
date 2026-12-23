<?php

declare(strict_types=1);

namespace Docs\Widgets;

// #region widgets/charts/8
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Partition;

final class UnitsByProduct extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Units sold';
    }

    public function content(Context $context): Chart
    {
        $item = new Columns(OrderItem::class);
        $products = Partition::by($context->scope(OrderItem::query()), $item->product->name)->sum($item->quantity);

        return Chart::bar()->horizontal()->partition('Units', $products);
    }
}
// #endregion widgets/charts/8
