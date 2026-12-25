<?php

declare(strict_types=1);

namespace Docs\Notifications;

// #region panels/notifications/toasts-1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;

/** @extends Action<Order> */
final class MarkAsShipped extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return ActionResult::success("Order #{$order->number} shipped.");
    }
}
// #endregion panels/notifications/toasts-1
