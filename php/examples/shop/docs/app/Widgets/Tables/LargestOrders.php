<?php

declare(strict_types=1);

namespace Docs\Widgets\Tables;

use App\Admin\OrderResource;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;
use SortDirection;

/** @extends TableWidget<Order> */
final class LargestOrders extends TableWidget
{
    protected string $resource = OrderResource::class;

    // #region widgets/dashboards/table-widgets-5
    public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
    {
        return $table->defaultSort($order->total, SortDirection::Descending);
    }
    // #endregion widgets/dashboards/table-widgets-5
}
