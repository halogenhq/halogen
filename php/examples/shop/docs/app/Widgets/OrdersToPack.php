<?php

declare(strict_types=1);

namespace Docs\Widgets;

// #region widgets/dashboards/table-widgets-1
use App\Admin\OrderResource;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<Order> */
final class OrdersToPack extends TableWidget
{
    protected string $resource = OrderResource::class;

    public function heading(Context $context): string
    {
        return 'To pack';
    }

    public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
    {
        return $table->tab('processing')->defaultSort($order->placed_at)->recordActions();
    }
}
// #endregion widgets/dashboards/table-widgets-1
