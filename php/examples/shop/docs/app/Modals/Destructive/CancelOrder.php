<?php

declare(strict_types=1);

namespace Docs\Modals\Destructive;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Color;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    // #region actions/modals/destructive
    public function definition(Definition $action): Definition
    {
        return $action->color(Color::Danger)
            ->requiresConfirmation()
            ->destructive();
    }
    // #endregion actions/modals/destructive

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success('Order cancelled.');
    }
}
