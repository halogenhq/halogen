<?php

declare(strict_types=1);

namespace Docs\Actions;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class ShipOrder extends Action
{
    protected string $model = Order::class;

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

    public function handle(Model $record, Input $input): null
    {
        $record->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return null;
    }
}
