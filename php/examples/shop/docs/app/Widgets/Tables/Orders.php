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
final class Orders extends TableWidget
{
    protected string $resource = OrderResource::class;

    // #region widgets/dashboards/table-widgets-6
    public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
    {
        return $table->perPage(10);
    }
    // #endregion widgets/dashboards/table-widgets-6
}
