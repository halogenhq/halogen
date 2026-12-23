<?php

declare(strict_types=1);

namespace Docs\Undo;

// #region actions/results/undo-2
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/**
 * Calls off a pending order and puts its items back on the shelf.
 *
 * @extends Action<Order>
 */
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
            ->visibleUsing(fn (Order $order): bool => $order->status === OrderStatus::Pending);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        foreach ($record->items()->orderBy('product_id')->get() as $item) {
            $item->product()->increment('stock', $item->quantity);
        }
        $record->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success('Order cancelled.')->undo(ReopenOrder::class);
    }
}
// #endregion actions/results/undo-2
