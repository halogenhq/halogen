<?php

declare(strict_types=1);

namespace Docs\Actions\Shortcut;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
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

    // #region actions/index/key-bindings
    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Truck)->keyBindings(KeyBinding::make(Key::S)->primary()->shift());
    }
    // #endregion actions/index/key-bindings

    public function handle(Model $record, Input $input): null
    {
        $record->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return null;
    }
}
