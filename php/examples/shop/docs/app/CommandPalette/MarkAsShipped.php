<?php

declare(strict_types=1);

namespace Docs\CommandPalette;

// #region panels/command-palette/key-bindings-1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class MarkAsShipped extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Truck)->keyBindings(KeyBinding::make(Key::S));
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return ActionResult::success("Order #{$record->number} shipped.");
    }
}
// #endregion panels/command-palette/key-bindings-1
