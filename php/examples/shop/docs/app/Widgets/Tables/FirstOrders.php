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
final class FirstOrders extends TableWidget
{
    protected string $resource = OrderResource::class;

    // #region widgets/dashboards/without-pagination
    public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
    {
        return $table->withoutPagination();
    }
    // #endregion widgets/dashboards/without-pagination
}
