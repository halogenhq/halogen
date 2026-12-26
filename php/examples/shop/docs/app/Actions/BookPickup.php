<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/index/call-a-service
use App\Enums\OrderStatus;
use App\Jobs\RequestPickup;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;

/** @extends Action<Order> */
final class BookPickup extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Processing])->save();
        RequestPickup::dispatch($order)->afterCommit();

        return ActionResult::success('Pickup requested.');
    }
}
// #endregion actions/index/call-a-service
