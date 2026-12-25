<?php

declare(strict_types=1);

namespace Docs\Modals\Heading;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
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

    // #region actions/modals/confirmation-3
    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalHeading('Cancel this order?')
            ->modalDescription('The customer gets no parcel; the order leaves the open tabs.')
            ->modalSubmitActionLabel('Cancel the order');
    }
    // #endregion actions/modals/confirmation-3

    public function handle(Order $order): null
    {
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return null;
    }
}
