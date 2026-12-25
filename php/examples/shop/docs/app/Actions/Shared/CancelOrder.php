<?php

declare(strict_types=1);

namespace Docs\Actions\Shared;

// #region actions/index/write-an-action-4
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success('Order cancelled.');
    }
}
// #endregion actions/index/write-an-action-4
