<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/confirmation-1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription('The customer gets no parcel, and the order leaves the open tabs.')
            ->modalSubmitActionLabel('Cancel the order')
            ->visibleUsing(fn (Order $order): bool => $order->status->isOpen());
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success("Order #{$order->number} cancelled.");
    }
}
// #endregion actions/modals/confirmation-1
