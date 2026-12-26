<?php

declare(strict_types=1);

namespace Docs\CommandPalette\Several;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class MarkAsShipped extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    // #region panels/command-palette/key-bindings-modifiers
    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Truck)->keyBindings(
            KeyBinding::make(Key::S)->shift(),
            KeyBinding::make(Key::Enter)->primary()->alt(),
        );
    }
    // #endregion panels/command-palette/key-bindings-modifiers

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return ActionResult::success("Order #{$order->number} shipped.");
    }
}
