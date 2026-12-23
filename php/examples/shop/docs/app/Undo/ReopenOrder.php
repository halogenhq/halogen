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
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/**
 * Opens a cancelled order again and takes its items off the shelf.
 *
 * @extends Action<Order>
 */
final class ReopenOrder extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::RotateCcw)
            ->label('Reopen')
            ->visibleUsing(fn (Order $order): bool => $order->status === OrderStatus::Cancelled);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        foreach ($record->items()->orderBy('product_id')->get() as $item) {
            $isTaken = $item->product()->where('stock', '>=', $item->quantity)->decrement('stock', $item->quantity) === 1;
            abort_unless($isTaken, 409, "There isn't enough stock to reopen this order.");
        }
        $record->forceFill(['status' => OrderStatus::Pending])->save();

        return ActionResult::success('Order reopened.');
    }
}
// #endregion actions/results/undo-2
