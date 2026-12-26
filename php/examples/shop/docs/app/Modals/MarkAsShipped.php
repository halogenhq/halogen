<?php

declare(strict_types=1);

namespace Docs\Modals;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;

/** @extends Action<Order> */
final class MarkAsShipped extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    // #region actions/modals/appearance
    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Truck)
            ->requiresConfirmation()
            ->modalHeading('Is the parcel packed?')
            ->modalDescription('The carrier collects it this afternoon.')
            ->modalIcon(Icon::PackageCheck)
            ->modalIconColor(Color::Success)
            ->modalWidth(Width::Sm);
    }
    // #endregion actions/modals/appearance

    public function handle(Order $order): null
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return null;
    }
}
