<?php

declare(strict_types=1);

namespace Docs\BulkActions;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\BulkAction;
use Halogen\Action\Fail;
use Halogen\Action\Skip;

/** @extends BulkAction<Order> */
final class RefundSelected extends BulkAction
{
    public function ability(): string
    {
        return 'refund';
    }

    // #region actions/bulk-actions/skip
    public function handle(Order $order): void
    {
        if ($order->status === OrderStatus::Pending) {
            throw new Skip('waiting for payment');
        }
        if ((float) $order->total === 0.0) {
            throw new Fail('nothing to refund');
        }

        $order->forceFill(['status' => OrderStatus::Cancelled])->save();
    }
    // #endregion actions/bulk-actions/skip
}
