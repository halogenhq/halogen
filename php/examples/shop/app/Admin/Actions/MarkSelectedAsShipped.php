<?php

declare(strict_types=1);

namespace App\Admin\Actions;

// #region getting-started/tutorial-actions/4
// #region actions/results/optimistic-2
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Order> */
final class MarkSelectedAsShipped extends BulkAction
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Mark as shipped')
            ->icon(Icon::Truck)
            ->deselectRecordsAfterCompletion()
            ->optimistic(fn (Columns $order): RowPatch => RowPatch::make()->set($order->status, OrderStatus::Shipped));
    }

    public function handle(Model $record, Input $input): void
    {
        $record->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();
    }
}
// #endregion actions/results/optimistic-2
// #endregion getting-started/tutorial-actions/4
