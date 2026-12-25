<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/confirmation-4
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** @extends Action<Order, NoInput> */
final class RefundOrder extends Action
{
    public function ability(): string
    {
        return 'refund';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Refund')
            ->icon(Icon::Undo2)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription('The customer gets back what they paid.')
            ->requiresPasswordConfirmation()
            ->visibleUsing(fn (Order $order): bool => $order->status !== OrderStatus::Cancelled);
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled, 'notes' => "Refunded \${$order->total}."])->save();

        return ActionResult::success("Order #{$order->number} refunded.");
    }
}
// #endregion actions/modals/confirmation-4
