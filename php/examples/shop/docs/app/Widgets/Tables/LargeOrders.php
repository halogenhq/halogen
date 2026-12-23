<?php

declare(strict_types=1);

namespace Docs\Widgets\Tables;

use App\Admin\OrderResource;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;
use Illuminate\Database\Eloquent\Builder;

/** @extends TableWidget<Order> */
final class LargeOrders extends TableWidget
{
    protected string $resource = OrderResource::class;

    // #region widgets/dashboards/table-widgets-3
    public function content(Context $context, WidgetTable $table, Columns $order): WidgetTable
    {
        return $table->queryUsing(fn (Builder $orders): Builder => $orders->where('total', '>=', 500));
    }
    // #endregion widgets/dashboards/table-widgets-3
}
