<?php

declare(strict_types=1);

namespace Docs\Widgets\Tables;

use App\Admin\OrderResource;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<Order> */
final class PendingOrders extends TableWidget
{
    protected string $resource = OrderResource::class;

    // #region widgets/dashboards/table-widgets-4
    public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
    {
        return $table->tab('pending');
    }
    // #endregion widgets/dashboards/table-widgets-4
}
