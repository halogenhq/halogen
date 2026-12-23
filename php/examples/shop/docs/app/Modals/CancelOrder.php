<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/confirmation-1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    protected string $model = Order::class;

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

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success("Order #{$record->number} cancelled.");
    }
}
// #endregion actions/modals/confirmation-1
