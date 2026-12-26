<?php

declare(strict_types=1);

namespace App\Admin\Actions;

// #region getting-started/tutorial-actions/2
// #region actions/results/optimistic-1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class MarkAsShipped extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Truck)->optimistic(
            fn (Columns $order): RowPatch => RowPatch::make()->set($order->status, OrderStatus::Shipped),
        );
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return ActionResult::success("Order #{$order->number} shipped.");
    }
}
// #endregion actions/results/optimistic-1
// #endregion getting-started/tutorial-actions/2
