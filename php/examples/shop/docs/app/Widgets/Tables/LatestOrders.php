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
final class LatestOrders extends TableWidget
{
    protected string $resource = OrderResource::class;

    // #region widgets/dashboards/table-widgets-7
    public function heading(Context $context): string
    {
        return 'Latest orders';
    }

    public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
    {
        return $table->defaultSort($order->placed_at, SortDirection::Descending)->limit(5);
    }
    // #endregion widgets/dashboards/table-widgets-7
}
