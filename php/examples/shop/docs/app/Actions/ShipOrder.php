<?php

declare(strict_types=1);

namespace Docs\Actions;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class ShipOrder extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    // #region actions/reference/1
    public function definition(Definition $action): Definition
    {
        return $action->name('mark-as-shipped')->icon(Icon::Truck);
    }
    // #endregion actions/reference/1

    public function handle(Order $order): null
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return null;
    }
}
